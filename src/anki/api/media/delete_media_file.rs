use crate::anki::api::{Endpoint, params};

pub struct DeleteMediaFile {
    filename: String,
}

pub struct DeleteMediaFileBuilder {
    filename: Option<String>,
}

impl DeleteMediaFile {
    pub fn builder() -> DeleteMediaFileBuilder {
        DeleteMediaFileBuilder { filename: None }
    }
}

impl DeleteMediaFileBuilder {
    pub fn filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn build(self) -> anyhow::Result<DeleteMediaFile> {
        Ok(DeleteMediaFile {
            filename: self.filename.ok_or_else(|| anyhow::anyhow!("filename is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    filename: String,
}

impl Endpoint for DeleteMediaFile {
    fn action(&self) -> &'static str {
        "deleteMediaFile"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            filename: self.filename.clone(),
        })
    }
}
