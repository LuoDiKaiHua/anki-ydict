use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct CardsToNotes {
    cards: Vec<CardId>,
}

pub struct CardsToNotesBuilder {
    cards: Option<Vec<CardId>>,
}

impl CardsToNotes {
    pub fn builder() -> CardsToNotesBuilder {
        CardsToNotesBuilder { cards: None }
    }
}

impl CardsToNotesBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn build(self) -> anyhow::Result<CardsToNotes> {
        Ok(CardsToNotes {
            cards: self.cards.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
}

impl Endpoint for CardsToNotes {
    fn action(&self) -> &'static str {
        "cardsToNotes"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
        })
    }
}
