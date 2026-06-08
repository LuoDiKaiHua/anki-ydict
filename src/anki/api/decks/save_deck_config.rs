use crate::anki::api::{Endpoint, params};
use crate::anki::models::DeckConfig;

pub struct SaveDeckConfig {
    config: DeckConfig,
}

pub struct SaveDeckConfigBuilder {
    config: Option<DeckConfig>,
}

impl SaveDeckConfig {
    pub fn builder() -> SaveDeckConfigBuilder {
        SaveDeckConfigBuilder { config: None }
    }
}

impl SaveDeckConfigBuilder {
    pub fn config(mut self, config: DeckConfig) -> Self {
        self.config = Some(config);
        self
    }

    pub fn build(self) -> anyhow::Result<SaveDeckConfig> {
        Ok(SaveDeckConfig {
            config: self.config.ok_or_else(|| anyhow::anyhow!("config is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    config: DeckConfig,
}

impl Endpoint for SaveDeckConfig {
    fn action(&self) -> &'static str {
        "saveDeckConfig"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            config: self.config.clone(),
        })
    }
}
