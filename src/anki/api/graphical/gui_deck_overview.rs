use crate::anki::api::{Endpoint, params};

pub struct GuiDeckOverview {
    name: String,
}

pub struct GuiDeckOverviewBuilder {
    name: Option<String>,
}

impl GuiDeckOverview {
    pub fn builder() -> GuiDeckOverviewBuilder {
        GuiDeckOverviewBuilder { name: None }
    }
}

impl GuiDeckOverviewBuilder {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn build(self) -> anyhow::Result<GuiDeckOverview> {
        Ok(GuiDeckOverview {
            name: self.name.ok_or_else(|| anyhow::anyhow!("name is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    name: String,
}

impl Endpoint for GuiDeckOverview {
    fn action(&self) -> &'static str {
        "guiDeckOverview"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            name: self.name.clone(),
        })
    }
}
