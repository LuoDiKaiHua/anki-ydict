use crate::anki::api::{Endpoint, params};
use crate::anki::models::ConfigId;

pub struct CloneDeckConfigId {
    name: String,
    clone_from: Option<ConfigId>,
}

pub struct CloneDeckConfigIdBuilder {
    name: Option<String>,
    clone_from: Option<ConfigId>,
}

impl CloneDeckConfigId {
    pub fn builder() -> CloneDeckConfigIdBuilder {
        CloneDeckConfigIdBuilder {
            name: None,
            clone_from: None,
        }
    }
}

impl CloneDeckConfigIdBuilder {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn clone_from(mut self, clone_from: ConfigId) -> Self {
        self.clone_from = Some(clone_from);
        self
    }

    pub fn build(self) -> anyhow::Result<CloneDeckConfigId> {
        Ok(CloneDeckConfigId {
            name: self.name.ok_or_else(|| anyhow::anyhow!("name is required"))?,
            clone_from: self.clone_from,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    clone_from: Option<ConfigId>,
}

impl Endpoint for CloneDeckConfigId {
    fn action(&self) -> &'static str {
        "cloneDeckConfigId"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            name: self.name.clone(),
            clone_from: self.clone_from,
        })
    }
}
