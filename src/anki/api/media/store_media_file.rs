use crate::anki::api::{Endpoint, params};

pub struct StoreMediaFile {
    filename: String,
    data: String,
}

pub struct StoreMediaFileBuilder {
    filename: Option<String>,
    data: Option<String>,
}

impl StoreMediaFile {
    pub fn builder() -> StoreMediaFileBuilder {
        StoreMediaFileBuilder {
            filename: None,
            data: None,
        }
    }
}

impl StoreMediaFileBuilder {
    pub fn filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn data(mut self, data: impl Into<String>) -> Self {
        self.data = Some(data.into());
        self
    }

    pub fn build(self) -> anyhow::Result<StoreMediaFile> {
        Ok(StoreMediaFile {
            filename: self.filename.ok_or_else(|| anyhow::anyhow!("filename is required"))?,
            data: self.data.ok_or_else(|| anyhow::anyhow!("data is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    filename: String,
    data: String,
}

impl Endpoint for StoreMediaFile {
    fn action(&self) -> &'static str {
        "storeMediaFile"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            filename: self.filename.clone(),
            data: self.data.clone(),
        })
    }
}
