use crate::anki::api::{Endpoint, params};

pub struct GuiDeckReview {
    name: String,
}

pub struct GuiDeckReviewBuilder {
    name: Option<String>,
}

impl GuiDeckReview {
    pub fn builder() -> GuiDeckReviewBuilder {
        GuiDeckReviewBuilder { name: None }
    }
}

impl GuiDeckReviewBuilder {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn build(self) -> anyhow::Result<GuiDeckReview> {
        Ok(GuiDeckReview {
            name: self.name.ok_or_else(|| anyhow::anyhow!("name is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    name: String,
}

impl Endpoint for GuiDeckReview {
    fn action(&self) -> &'static str {
        "guiDeckReview"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            name: self.name.clone(),
        })
    }
}
