use crate::anki::api::{Endpoint, params};

pub struct RetrieveMediaFile {
    filename: String,
}

pub struct RetrieveMediaFileBuilder {
    filename: Option<String>,
}

impl RetrieveMediaFile {
    pub fn builder() -> RetrieveMediaFileBuilder {
        RetrieveMediaFileBuilder { filename: None }
    }
}

impl RetrieveMediaFileBuilder {
    pub fn filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn build(self) -> anyhow::Result<RetrieveMediaFile> {
        Ok(RetrieveMediaFile {
            filename: self.filename.ok_or_else(|| anyhow::anyhow!("filename is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    filename: String,
}

impl Endpoint for RetrieveMediaFile {
    fn action(&self) -> &'static str {
        "retrieveMediaFile"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            filename: self.filename.clone(),
        })
    }
}
