use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct Unsuspend {
    cards: Vec<CardId>,
}

pub struct UnsuspendBuilder {
    cards: Option<Vec<CardId>>,
}

impl Unsuspend {
    pub fn builder() -> UnsuspendBuilder {
        UnsuspendBuilder { cards: None }
    }
}

impl UnsuspendBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn build(self) -> anyhow::Result<Unsuspend> {
        Ok(Unsuspend {
            cards: self.cards.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
}

impl Endpoint for Unsuspend {
    fn action(&self) -> &'static str {
        "unsuspend"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
        })
    }
}
