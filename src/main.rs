use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};

mod anki;
mod anki_card;
mod http;
mod print;
mod render;
mod youdao;

use anki::AnkiClient;
use anki_card::ConflictPolicy as AnkiConflictPolicy;
use http::HttpClientOptions;
use print::{print_not_found, print_query_result, print_separator};
use youdao::WordQueryTask;

#[tokio::main]
async fn main() -> Result<()> {
    Cli::parse().run().await
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// 待查询的单词（可传多个）
    #[arg(num_args = 1..)]
    words: Vec<String>,

    /// 查询后写入 Anki 卡片
    #[arg(long)]
    anki: bool,

    /// Deck 名称
    #[arg(short, long, required_if_eq("anki", "true"))]
    deck: Option<String>,

    /// AnkiConnect 主机
    #[arg(long, default_value = "localhost")]
    host: String,

    /// AnkiConnect 端口
    #[arg(long, default_value = "8765")]
    port: u16,

    /// 写入前在浏览器中预览并确认
    #[arg(long)]
    preview: bool,

    /// 重复单词的处理方式：ignore 跳过、replace 更新、error 报错、allow 允许重复
    #[arg(long, value_enum, default_value = "i")]
    conflict: ConflictPolicy,

    /// HTTP/HTTPS 代理地址，如 http://127.0.0.1:7890（未指定时沿用 HTTP_PROXY 等环境变量）
    #[arg(long)]
    proxy: Option<String>,

    /// 禁用代理（忽略 --proxy 及环境变量中的系统代理）
    #[arg(long)]
    no_proxy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ConflictPolicy {
    #[value(name = "e", alias = "error")]
    Error,
    #[value(name = "i", alias = "ignore")]
    Ignore,
    #[value(name = "r", alias = "replace")]
    Replace,
    #[value(name = "a", alias = "allow")]
    Allow,
}

impl From<ConflictPolicy> for AnkiConflictPolicy {
    fn from(value: ConflictPolicy) -> Self {
        match value {
            ConflictPolicy::Error => AnkiConflictPolicy::Error,
            ConflictPolicy::Ignore => AnkiConflictPolicy::Ignore,
            ConflictPolicy::Replace => AnkiConflictPolicy::Replace,
            ConflictPolicy::Allow => AnkiConflictPolicy::Allow,
        }
    }
}

impl Cli {
    async fn run(self) -> Result<()> {
        let http = HttpClientOptions {
            proxy: self.proxy,
            no_proxy: self.no_proxy,
        };

        let anki = if self.anki {
            let deck = self.deck.context("使用 --anki 时必须指定 --deck")?;
            Some((deck, AnkiClient::new(self.host, self.port)?, self.conflict.into()))
        } else {
            None
        };

        let mut query_results = Vec::new();
        for (i, word) in self.words.into_iter().enumerate() {
            if i > 0 {
                print_separator();
                println!();
            }

            let query_result = WordQueryTask::new(word, &http)?.query_record().await?;

            if !query_result.is_found() {
                print_not_found(query_result.word());
                continue;
            }

            if anki.is_some() && !self.preview {
                print_query_result(&query_result);
            } else if anki.is_none() {
                print_query_result(&query_result);
            }

            query_results.push(query_result);
        }

        if let Some((deck, client, conflict)) = anki {
            if !self.preview && !query_results.is_empty() {
                println!();
            }
            anki_card::write_cards(&client, &query_results, &deck, self.preview, conflict).await?;
        }

        Ok(())
    }
}
