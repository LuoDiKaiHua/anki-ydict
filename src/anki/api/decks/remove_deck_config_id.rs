use crate::anki::api::{Endpoint, params};
use crate::anki::models::ConfigId;

pub struct RemoveDeckConfigId {
    config_id: ConfigId,
}

pub struct RemoveDeckConfigIdBuilder {
    config_id: Option<ConfigId>,
}

impl RemoveDeckConfigId {
    pub fn builder() -> RemoveDeckConfigIdBuilder {
        RemoveDeckConfigIdBuilder { config_id: None }
    }
}

impl RemoveDeckConfigIdBuilder {
    pub fn config_id(mut self, config_id: ConfigId) -> Self {
        self.config_id = Some(config_id);
        self
    }

    pub fn build(self) -> anyhow::Result<RemoveDeckConfigId> {
        Ok(RemoveDeckConfigId {
            config_id: self.config_id.ok_or_else(|| anyhow::anyhow!("config_id is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    config_id: ConfigId,
}

impl Endpoint for RemoveDeckConfigId {
    fn action(&self) -> &'static str {
        "removeDeckConfigId"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            config_id: self.config_id,
        })
    }
}
