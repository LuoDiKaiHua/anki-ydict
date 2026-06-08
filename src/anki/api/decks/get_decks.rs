use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct GetDecks {
    cards: Vec<CardId>,
}

pub struct GetDecksBuilder {
    cards: Option<Vec<CardId>>,
}

impl GetDecks {
    pub fn builder() -> GetDecksBuilder {
        GetDecksBuilder { cards: None }
    }
}

impl GetDecksBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn build(self) -> anyhow::Result<GetDecks> {
        Ok(GetDecks {
            cards: self.cards.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
}

impl Endpoint for GetDecks {
    fn action(&self) -> &'static str {
        "getDecks"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
        })
    }
}
