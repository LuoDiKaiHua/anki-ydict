mod css;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result};
use minijinja::{AutoEscape, Environment, Value};
use regex::Regex;
use serde::Serialize;

use crate::youdao::WordQueryResult;

pub const MODEL_NAME: &str = "问答题";
pub const FIELD_FRONT: &str = "正面";
pub const FIELD_BACK: &str = "背面";

const FRONT_TEMPLATE: &str = r#"{{ css|safe }}
<div class="ydc-card ydc-front">
<div class="ydc-word">{{ word }}</div>
{% if uk or us %}<div class="ydc-phon">{% if uk %}英 {{ uk }}{% endif %}{% if uk and us %}&nbsp;&nbsp;{% endif %}{% if us %}美 {{ us }}{% endif %}</div>{% endif %}
</div>"#;

const BACK_TEMPLATE: &str = r#"{{ css|safe }}
<div class="ydc-card ydc-back">
{% for definition in definitions %}
<div class="ydc-defs">{% if definition.pos %}<span class="ydc-pos">{{ definition.pos }}</span>{% endif %}<div class="ydc-senses">
{% for sense in definition.senses %}
<div class="ydc-sense"><span class="ydc-dot">·</span><span class="ydc-sense-body">{% if sense.marker %}<span class="ydc-marker">{{ sense.marker }}</span>{% endif %}{{ sense.text }}</span></div>
{% endfor %}
</div></div>
{% endfor %}
{% if definitions and examples %}<hr class="ydc-rule">{% endif %}
{% for example in examples %}
<div class="ydc-ex"><div class="ydc-en">{% for part in example.parts %}{% if part.highlight %}<span class="ydc-hl">{{ part.text }}</span>{% else %}{{ part.text }}{% endif %}{% endfor %}</div><div class="ydc-zh">{{ example.translation }}</div></div>
{% endfor %}
</div>"#;

const PREVIEW_TEMPLATE: &str = r#"<!doctype html><meta charset="utf-8">
<body style="background:#d7d9dd;margin:0;padding:36px;">
<div style="display:flex;gap:28px;max-width:1180px;margin:0 auto;align-items:flex-start;">
{% for col in columns %}
<div style="flex:1;background:{{ col.panel }};border-radius:16px;padding:24px;">
<div style="text-align:center;color:#9aa0a6;font-size:13px;margin-bottom:16px;">{{ col.title }}</div>
<div class="{{ col.cls }}">
<div style="background:{{ col.card }};border-radius:12px;padding:24px;margin-bottom:16px;"><div style="color:#9aa0a6;font-size:12px;margin-bottom:8px;">正面</div>{{ front|safe }}</div>
<div style="background:{{ col.card }};border-radius:12px;padding:24px;"><div style="color:#9aa0a6;font-size:12px;margin-bottom:8px;">背面</div>{{ back|safe }}</div>
</div>
</div>
{% endfor %}
</div></body>"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardHtml {
    pub front: String,
    pub back: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct HighlightPart {
    text: String,
    highlight: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct RenderedExample {
    parts: Vec<HighlightPart>,
    translation: String,
}

pub fn render_card(result: &WordQueryResult) -> Result<CardHtml> {
    Ok(CardHtml {
        front: render_front(result)?,
        back: render_back(result)?,
    })
}

pub fn render_preview_page(front: &str, back: &str) -> Result<String> {
    let env = template_env()?;
    let template = env.get_template("preview")?;
    let columns = vec![
        minijinja::context! {
            title => "浅色",
            panel => "#f0f1f3",
            card => "#fff",
            cls => "",
        },
        minijinja::context! {
            title => "深色 (night mode)",
            panel => "#1c1c1e",
            card => "#2b2b2b",
            cls => "nightMode",
        },
    ];

    template
        .render(minijinja::context! {
            front => Value::from_safe_string(front.to_string()),
            back => Value::from_safe_string(back.to_string()),
            columns => columns,
        })
        .context("failed to render preview page")
}

pub fn preview_in_browser(result: &WordQueryResult) -> Result<bool> {
    let card = render_card(result)?;
    let page = render_preview_page(&card.front, &card.back)?;
    let path = write_preview_file(&page)?;
    open_preview_file(&path)?;

    println!("预览已在浏览器中打开: {}", path.display());
    print!("确认写入 Anki? [y/N]: ");
    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;

    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}

pub fn word_from_front_field(front: &str) -> Option<String> {
    static WORD: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let pattern = WORD.get_or_init(|| Regex::new(r#"class="ydc-word">([^<]*)<"#).expect("word regex"));

    pattern
        .captures(front)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().trim().to_owned())
        .filter(|word| !word.is_empty())
}

fn render_front(result: &WordQueryResult) -> Result<String> {
    let env = template_env()?;
    env.get_template("front")?
        .render(minijinja::context! {
            css => Value::from_safe_string(css::CARD_CSS.to_string()),
            word => result.word(),
            uk => result.phonetic("英").unwrap_or_default(),
            us => result.phonetic("美").unwrap_or_default(),
        })
        .context("failed to render card front")
}

fn render_back(result: &WordQueryResult) -> Result<String> {
    let examples = result
        .examples()
        .iter()
        .take(3)
        .map(|example| RenderedExample {
            parts: highlight_parts(example.original(), result.word()),
            translation: example.translation().to_owned(),
        })
        .collect::<Vec<_>>();

    let env = template_env()?;
    env.get_template("back")?
        .render(minijinja::context! {
            css => Value::from_safe_string(css::CARD_CSS.to_string()),
            definitions => result.definitions(),
            examples => examples,
        })
        .context("failed to render card back")
}

fn highlight_parts(text: &str, word: &str) -> Vec<HighlightPart> {
    if word.is_empty() {
        return vec![HighlightPart {
            text: text.to_owned(),
            highlight: false,
        }];
    }

    let pattern = word_pattern(word);
    let mut parts = Vec::new();
    let mut last = 0usize;

    for capture in pattern.captures_iter(text) {
        let matched = capture.get(0).unwrap();
        if matched.start() > last {
            parts.push(HighlightPart {
                text: text[last..matched.start()].to_owned(),
                highlight: false,
            });
        }
        parts.push(HighlightPart {
            text: matched.as_str().to_owned(),
            highlight: true,
        });
        last = matched.end();
    }

    if last < text.len() {
        parts.push(HighlightPart {
            text: text[last..].to_owned(),
            highlight: false,
        });
    }

    if parts.is_empty() {
        parts.push(HighlightPart {
            text: text.to_owned(),
            highlight: false,
        });
    }

    parts
}

fn word_pattern(word: &str) -> Regex {
    let escaped = regex::escape(word);
    let mut alts = vec![format!(r"{escaped}(?:s|es|ed|ing|d|ly|ies|er|est)?")];

    if word.ends_with('e') && word.len() > 1 {
        alts.push(format!(r"{}(?:ing|ed|es)", regex::escape(&word[..word.len() - 1])));
    }

    if word.ends_with('y') && word.len() > 1 {
        alts.push(format!(r"{}(?:ies|ied)", regex::escape(&word[..word.len() - 1])));
    }

    Regex::new(&format!(r"(?i)\b(?:{})\b", alts.join("|"))).expect("word pattern")
}

fn template_env() -> Result<Environment<'static>> {
    let mut env = Environment::new();
    env.set_auto_escape_callback(|name| {
        if name == "front" || name == "back" {
            AutoEscape::Html
        } else {
            AutoEscape::None
        }
    });
    env.add_template("front", FRONT_TEMPLATE)?;
    env.add_template("back", BACK_TEMPLATE)?;
    env.add_template("preview", PREVIEW_TEMPLATE)?;
    Ok(env)
}

fn write_preview_file(page: &str) -> Result<PathBuf> {
    let mut file = tempfile::Builder::new()
        .prefix("anki_preview_")
        .suffix(".html")
        .tempfile()
        .context("failed to create preview file")?;
    io::Write::write_all(&mut file, page.as_bytes())?;
    let (_file, path) = file
        .keep()
        .map_err(|err| err.error)
        .context("failed to persist preview file")?;
    Ok(path)
}

fn open_preview_file(path: &PathBuf) -> Result<()> {
    Command::new("open")
        .arg(path)
        .spawn()
        .context("failed to open preview in browser")?;
    Ok(())
}
