use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct CardsInfo {
    cards: Vec<CardId>,
}

pub struct CardsInfoBuilder {
    cards: Option<Vec<CardId>>,
}

impl CardsInfo {
    pub fn builder() -> CardsInfoBuilder {
        CardsInfoBuilder { cards: None }
    }
}

impl CardsInfoBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn build(self) -> anyhow::Result<CardsInfo> {
        Ok(CardsInfo {
            cards: self.cards.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
}

impl Endpoint for CardsInfo {
    fn action(&self) -> &'static str {
        "cardsInfo"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
        })
    }
}
