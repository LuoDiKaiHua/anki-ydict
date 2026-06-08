use crate::anki::api::{Endpoint, params};

pub struct FindCards {
    query: String,
}

pub struct FindCardsBuilder {
    query: Option<String>,
}

impl FindCards {
    pub fn builder() -> FindCardsBuilder {
        FindCardsBuilder { query: None }
    }
}

impl FindCardsBuilder {
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn build(self) -> anyhow::Result<FindCards> {
        Ok(FindCards {
            query: self.query.ok_or_else(|| anyhow::anyhow!("query is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    query: String,
}

impl Endpoint for FindCards {
    fn action(&self) -> &'static str {
        "findCards"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            query: self.query.clone(),
        })
    }
}
