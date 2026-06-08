use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct AreDue {
    cards: Vec<CardId>,
}

pub struct AreDueBuilder {
    cards: Option<Vec<CardId>>,
}

impl AreDue {
    pub fn builder() -> AreDueBuilder {
        AreDueBuilder { cards: None }
    }
}

impl AreDueBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn build(self) -> anyhow::Result<AreDue> {
        Ok(AreDue {
            cards: self.cards.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
}

impl Endpoint for AreDue {
    fn action(&self) -> &'static str {
        "areDue"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
        })
    }
}
