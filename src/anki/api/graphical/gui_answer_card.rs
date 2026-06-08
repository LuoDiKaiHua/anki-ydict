use crate::anki::api::{Endpoint, params};

pub struct GuiAnswerCard {
    ease: u32,
}

pub struct GuiAnswerCardBuilder {
    ease: Option<u32>,
}

impl GuiAnswerCard {
    pub fn builder() -> GuiAnswerCardBuilder {
        GuiAnswerCardBuilder { ease: None }
    }
}

impl GuiAnswerCardBuilder {
    pub fn ease(mut self, ease: u32) -> Self {
        self.ease = Some(ease);
        self
    }

    pub fn build(self) -> anyhow::Result<GuiAnswerCard> {
        Ok(GuiAnswerCard {
            ease: self.ease.ok_or_else(|| anyhow::anyhow!("ease is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    ease: u32,
}

impl Endpoint for GuiAnswerCard {
    fn action(&self) -> &'static str {
        "guiAnswerCard"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params { ease: self.ease })
    }
}
