use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct ChangeDeck {
    cards: Vec<CardId>,
    deck: String,
}

pub struct ChangeDeckBuilder {
    cards: Option<Vec<CardId>>,
    deck: Option<String>,
}

impl ChangeDeck {
    pub fn builder() -> ChangeDeckBuilder {
        ChangeDeckBuilder {
            cards: None,
            deck: None,
        }
    }
}

impl ChangeDeckBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn deck(mut self, deck: impl Into<String>) -> Self {
        self.deck = Some(deck.into());
        self
    }

    pub fn build(self) -> anyhow::Result<ChangeDeck> {
        Ok(ChangeDeck {
            cards: self.cards.unwrap_or_default(),
            deck: self.deck.ok_or_else(|| anyhow::anyhow!("deck is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
    deck: String,
}

impl Endpoint for ChangeDeck {
    fn action(&self) -> &'static str {
        "changeDeck"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
            deck: self.deck.clone(),
        })
    }
}
