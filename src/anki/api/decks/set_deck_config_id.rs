use crate::anki::api::{Endpoint, params};
use crate::anki::models::ConfigId;

pub struct SetDeckConfigId {
    decks: Vec<String>,
    config_id: ConfigId,
}

pub struct SetDeckConfigIdBuilder {
    decks: Option<Vec<String>>,
    config_id: Option<ConfigId>,
}

impl SetDeckConfigId {
    pub fn builder() -> SetDeckConfigIdBuilder {
        SetDeckConfigIdBuilder {
            decks: None,
            config_id: None,
        }
    }
}

impl SetDeckConfigIdBuilder {
    pub fn decks(mut self, decks: Vec<String>) -> Self {
        self.decks = Some(decks);
        self
    }

    pub fn config_id(mut self, config_id: ConfigId) -> Self {
        self.config_id = Some(config_id);
        self
    }

    pub fn build(self) -> anyhow::Result<SetDeckConfigId> {
        Ok(SetDeckConfigId {
            decks: self.decks.unwrap_or_default(),
            config_id: self.config_id.ok_or_else(|| anyhow::anyhow!("config_id is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    decks: Vec<String>,
    config_id: ConfigId,
}

impl Endpoint for SetDeckConfigId {
    fn action(&self) -> &'static str {
        "setDeckConfigId"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            decks: self.decks.clone(),
            config_id: self.config_id,
        })
    }
}
