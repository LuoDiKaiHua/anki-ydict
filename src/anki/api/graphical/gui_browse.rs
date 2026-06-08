use crate::anki::api::{Endpoint, params};

pub struct GuiBrowse {
    query: Option<String>,
}

pub struct GuiBrowseBuilder {
    query: Option<String>,
}

impl GuiBrowse {
    pub fn builder() -> GuiBrowseBuilder {
        GuiBrowseBuilder { query: None }
    }
}

impl GuiBrowseBuilder {
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn build(self) -> GuiBrowse {
        GuiBrowse { query: self.query }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    #[serde(skip_serializing_if = "Option::is_none")]
    query: Option<String>,
}

impl Endpoint for GuiBrowse {
    fn action(&self) -> &'static str {
        "guiBrowse"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        if self.query.is_none() {
            return None;
        }

        params(Params {
            query: self.query.clone(),
        })
    }
}
