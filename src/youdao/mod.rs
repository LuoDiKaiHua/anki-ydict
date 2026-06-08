use anyhow::{Result, anyhow};
use regex::Regex;
use reqwest::{Client, Url};
use serde::Serialize;
use skyscraper::{
    html,
    xpath::{self, XpathItemTree},
};

const YOUDAO_BASE_URL: &str = "https://dict.youdao.com/w/eng";
const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36";

const POS_TOKENS: &[&str] = &[
    "adj.", "adv.", "n.", "v.", "vt.", "vi.", "prep.", "conj.", "pron.", "num.", "art.", "int.", "abbr.", "aux.",
    "modal.",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pronounce {
    kind: String,
    value: String,
}

impl Pronounce {
    pub fn new(kind: String, value: String) -> Self {
        Self { kind, value }
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SenseItem {
    pub marker: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Definition {
    pub pos: Option<String>,
    pub senses: Vec<SenseItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Example {
    original: String,
    translation: String,
}

impl Example {
    pub fn new(original: String, translation: String) -> Self {
        Self { original, translation }
    }

    pub fn original(&self) -> &str {
        &self.original
    }

    pub fn translation(&self) -> &str {
        &self.translation
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordQueryResult {
    word: String,
    pronounces: Vec<Pronounce>,
    definitions: Vec<Definition>,
    examples: Vec<Example>,
}

impl WordQueryResult {
    pub fn new(word: String, pronounces: Vec<Pronounce>, definitions: Vec<Definition>, examples: Vec<Example>) -> Self {
        Self {
            word,
            pronounces,
            definitions,
            examples,
        }
    }

    pub fn word(&self) -> &str {
        &self.word
    }

    pub fn pronounces(&self) -> &[Pronounce] {
        &self.pronounces
    }

    pub fn definitions(&self) -> &[Definition] {
        &self.definitions
    }

    pub fn examples(&self) -> &[Example] {
        &self.examples
    }

    pub fn phonetic(&self, kind_prefix: &str) -> Option<&str> {
        self.pronounces
            .iter()
            .find(|item| item.kind().starts_with(kind_prefix))
            .map(Pronounce::value)
    }

    /// 发音、释义、例句均为空时，视为未找到该单词，不应写入 Anki。
    pub fn is_found(&self) -> bool {
        !self.pronounces.is_empty() || !self.definitions.is_empty() || !self.examples.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct WordQueryTask {
    word: String,
    client: Client,
}

impl WordQueryTask {
    pub fn new(word: impl Into<String>, http: &crate::http::HttpClientOptions) -> Result<Self> {
        let client = http.build_with_user_agent(Some(USER_AGENT))?;

        Ok(Self {
            word: word.into(),
            client,
        })
    }

    async fn request_youdao(&self) -> Result<String> {
        let url = word_url(&self.word)?;
        let text = self.client.get(url).send().await?.error_for_status()?.text().await?;

        Ok(text)
    }

    pub async fn query_record(&self) -> Result<WordQueryResult> {
        let html_text = self.request_youdao().await?;
        parse_query_result(&self.word, &html_text)
    }
}

fn word_url(word: &str) -> Result<Url> {
    let mut url = Url::parse(YOUDAO_BASE_URL)?;
    url.path_segments_mut()
        .map_err(|_| anyhow!("invalid youdao base URL"))?
        .push(word);

    Ok(url)
}

fn parse_query_result(requested_word: &str, html_text: &str) -> Result<WordQueryResult> {
    let html_tree = html::parse(html_text)?;
    let word = parse_keyword(&html_tree)?.unwrap_or_else(|| requested_word.to_owned());
    let pronounces = parse_pronounces(&html_tree)?;
    let definitions = parse_definitions(&html_tree)?;
    let examples = parse_examples(&html_tree)?;

    Ok(WordQueryResult::new(word, pronounces, definitions, examples))
}

fn parse_keyword(html_tree: &XpathItemTree) -> Result<Option<String>> {
    let keyword_xpath = xpath::parse("(//span[contains(@class,'keyword')])[1]/text()")?;
    let keyword = keyword_xpath
        .apply(html_tree)?
        .into_iter()
        .next()
        .map(|node| clean_text(&node.extract_into_node().text_content(html_tree), " "))
        .filter(|word| !word.is_empty());

    Ok(keyword)
}

fn parse_pronounces(html_tree: &XpathItemTree) -> Result<Vec<Pronounce>> {
    let pronounces = xpath::parse("//div[contains(@class,'baav')]/span[contains(@class,'pronounce')]")?
        .apply(html_tree)?
        .into_iter()
        .filter_map(|it| {
            it.as_node().ok().and_then(|n| n.as_element_node().ok()).and_then(|nd| {
                let kind: String = nd.text(html_tree).map(|s| s.trim().into()).unwrap_or_default();
                let value = nd
                    .children(html_tree)
                    .find_map(|cd| {
                        cd.as_element_node()
                            .ok()
                            .map(|n| clean_text(&n.text_content(html_tree), r" "))
                    })
                    .unwrap_or_default();
                if kind.is_empty() || value.is_empty() {
                    None
                } else {
                    Some(Pronounce::new(kind, value))
                }
            })
        })
        .collect::<Vec<Pronounce>>();
    Ok(pronounces)
}

fn parse_definitions(html_tree: &XpathItemTree) -> Result<Vec<Definition>> {
    let trans_xpath = xpath::parse(r"(//div[contains(@class,'trans-container')])[1]/ul/li")?;
    let definitions = trans_xpath
        .apply(html_tree)?
        .into_iter()
        .filter_map(|item| {
            item.as_node()
                .ok()
                .map(|node| clean_text(&node.text_content(html_tree), " "))
        })
        .filter(|text| !text.is_empty())
        .map(|text| parse_definition_line(&text))
        .collect();

    Ok(definitions)
}

fn parse_definition_line(line: &str) -> Definition {
    let mut tokens = line.splitn(2, char::is_whitespace);
    let first = tokens.next().unwrap_or_default();
    let rest = tokens.next().unwrap_or_default();

    let (pos, body) = if POS_TOKENS.contains(&first) {
        (Some(first.to_owned()), rest)
    } else {
        (None, line)
    };

    Definition {
        pos,
        senses: split_senses(body),
    }
}

fn split_senses(text: &str) -> Vec<SenseItem> {
    static MARKER: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let marker = MARKER.get_or_init(|| Regex::new(r"^<([^>]+)>\s*").expect("marker regex"));

    text.split(['；', ';'])
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            if let Some(caps) = marker.captures(segment) {
                SenseItem {
                    marker: caps.get(1).map(|m| m.as_str().to_owned()),
                    text: segment[caps.get(0).unwrap().end()..].trim().to_owned(),
                }
            } else {
                SenseItem {
                    marker: None,
                    text: segment.to_owned(),
                }
            }
        })
        .collect()
}

fn parse_examples(html_tree: &XpathItemTree) -> Result<Vec<Example>> {
    let example_xpath = xpath::parse(r"//div[@id='examplesToggle']/div[@id='bilingual']/ul/li/p[position()<3]")?;
    let example_parts = example_xpath
        .apply(html_tree)?
        .into_iter()
        .filter_map(|item| {
            item.as_node()
                .ok()
                .map(|node| clean_inline_text(&node.text_content(html_tree)))
        })
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>();

    let examples = example_parts
        .chunks_exact(2)
        .map(|pair| Example::new(pair[0].clone(), pair[1].clone()))
        .collect();

    Ok(examples)
}

fn clean_inline_text(text: &str) -> String {
    clean_text(text, " ")
        .replace(" .", ".")
        .replace(" ,", ",")
        .replace(" !", "!")
        .replace(" ?", "?")
        .replace(" ;", ";")
        .replace(" :", ":")
}

fn clean_text(text: &str, separator: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(separator)
}
