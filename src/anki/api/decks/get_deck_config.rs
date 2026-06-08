use crate::anki::api::{Endpoint, params};

pub struct GetDeckConfig {
    deck: String,
}

pub struct GetDeckConfigBuilder {
    deck: Option<String>,
}

impl GetDeckConfig {
    pub fn builder() -> GetDeckConfigBuilder {
        GetDeckConfigBuilder { deck: None }
    }
}

impl GetDeckConfigBuilder {
    pub fn deck(mut self, deck: impl Into<String>) -> Self {
        self.deck = Some(deck.into());
        self
    }

    pub fn build(self) -> anyhow::Result<GetDeckConfig> {
        Ok(GetDeckConfig {
            deck: self.deck.ok_or_else(|| anyhow::anyhow!("deck is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    deck: String,
}

impl Endpoint for GetDeckConfig {
    fn action(&self) -> &'static str {
        "getDeckConfig"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            deck: self.deck.clone(),
        })
    }
}
