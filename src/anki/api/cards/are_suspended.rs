use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct AreSuspended {
    cards: Vec<CardId>,
}

pub struct AreSuspendedBuilder {
    cards: Option<Vec<CardId>>,
}

impl AreSuspended {
    pub fn builder() -> AreSuspendedBuilder {
        AreSuspendedBuilder { cards: None }
    }
}

impl AreSuspendedBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn build(self) -> anyhow::Result<AreSuspended> {
        Ok(AreSuspended {
            cards: self.cards.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
}

impl Endpoint for AreSuspended {
    fn action(&self) -> &'static str {
        "areSuspended"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
        })
    }
}
