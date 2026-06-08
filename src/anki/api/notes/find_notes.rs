use crate::anki::api::{Endpoint, params};

pub struct FindNotes {
    query: String,
}

pub struct FindNotesBuilder {
    query: Option<String>,
}

impl FindNotes {
    pub fn builder() -> FindNotesBuilder {
        FindNotesBuilder { query: None }
    }
}

impl FindNotesBuilder {
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn build(self) -> anyhow::Result<FindNotes> {
        Ok(FindNotes {
            query: self.query.ok_or_else(|| anyhow::anyhow!("query is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    query: String,
}

impl Endpoint for FindNotes {
    fn action(&self) -> &'static str {
        "findNotes"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            query: self.query.clone(),
        })
    }
}
