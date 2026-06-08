use crate::anki::api::{Endpoint, params};

pub struct DeleteDecks {
    decks: Vec<String>,
    cards_too: bool,
}

pub struct DeleteDecksBuilder {
    decks: Option<Vec<String>>,
    cards_too: bool,
}

impl DeleteDecks {
    pub fn builder() -> DeleteDecksBuilder {
        DeleteDecksBuilder {
            decks: None,
            cards_too: false,
        }
    }
}

impl DeleteDecksBuilder {
    pub fn decks(mut self, decks: Vec<String>) -> Self {
        self.decks = Some(decks);
        self
    }

    pub fn cards_too(mut self, cards_too: bool) -> Self {
        self.cards_too = cards_too;
        self
    }

    pub fn build(self) -> anyhow::Result<DeleteDecks> {
        Ok(DeleteDecks {
            decks: self.decks.unwrap_or_default(),
            cards_too: self.cards_too,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    decks: Vec<String>,
    cards_too: bool,
}

impl Endpoint for DeleteDecks {
    fn action(&self) -> &'static str {
        "deleteDecks"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            decks: self.decks.clone(),
            cards_too: self.cards_too,
        })
    }
}
