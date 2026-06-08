use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct Suspend {
    cards: Vec<CardId>,
}

pub struct SuspendBuilder {
    cards: Option<Vec<CardId>>,
}

impl Suspend {
    pub fn builder() -> SuspendBuilder {
        SuspendBuilder { cards: None }
    }
}

impl SuspendBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn build(self) -> anyhow::Result<Suspend> {
        Ok(Suspend {
            cards: self.cards.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
}

impl Endpoint for Suspend {
    fn action(&self) -> &'static str {
        "suspend"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
        })
    }
}
