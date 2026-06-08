use crate::anki::api::{Endpoint, params};

pub struct CreateDeck {
    deck: String,
}

pub struct CreateDeckBuilder {
    deck: Option<String>,
}

impl CreateDeck {
    pub fn builder() -> CreateDeckBuilder {
        CreateDeckBuilder { deck: None }
    }
}

impl CreateDeckBuilder {
    pub fn deck(mut self, deck: impl Into<String>) -> Self {
        self.deck = Some(deck.into());
        self
    }

    pub fn build(self) -> anyhow::Result<CreateDeck> {
        Ok(CreateDeck {
            deck: self.deck.ok_or_else(|| anyhow::anyhow!("deck is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    deck: String,
}

impl Endpoint for CreateDeck {
    fn action(&self) -> &'static str {
        "createDeck"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            deck: self.deck.clone(),
        })
    }
}
