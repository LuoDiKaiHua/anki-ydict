use crate::anki::api::{Endpoint, params};
use crate::anki::models::MultiAction;

pub struct Multi {
    actions: Vec<MultiAction>,
}

pub struct MultiBuilder {
    actions: Vec<MultiAction>,
}

impl Multi {
    pub fn builder() -> MultiBuilder {
        MultiBuilder { actions: Vec::new() }
    }
}

impl MultiBuilder {
    pub fn action(mut self, action: MultiAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn actions(mut self, actions: Vec<MultiAction>) -> Self {
        self.actions = actions;
        self
    }

    pub fn build(self) -> Multi {
        Multi { actions: self.actions }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    actions: Vec<MultiAction>,
}

impl Endpoint for Multi {
    fn action(&self) -> &'static str {
        "multi"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            actions: self.actions.clone(),
        })
    }
}
