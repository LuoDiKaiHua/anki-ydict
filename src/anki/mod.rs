use anyhow::Result;
use reqwest::Client;
use serde::de::DeserializeOwned;

pub mod api;
pub mod models;

use models::{request::RequestBody, result::Response};

#[derive(Debug)]
pub struct AnkiClient {
    host: String,
    port: u16,
    client: Client,
}

impl AnkiClient {
    pub fn new(host: String, port: u16) -> Result<Self> {
        let client = crate::http::HttpClientOptions::default().build_direct()?;
        Ok(Self { host, port, client })
    }

    pub(crate) fn endpoint_url(&self) -> String {
        let scheme = if self.host.starts_with("http") { "" } else { "http://" };

        format!("{}{}:{}", scheme, self.host.trim_end_matches('/'), self.port)
    }

    pub(crate) async fn invoke<T>(&self, action: &str, params: Option<serde_json::Value>) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let body = RequestBody::new(action, params);
        let response = self
            .client
            .post(self.endpoint_url())
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json::<Response<T>>()
            .await?;

        response.into_result()
    }

    pub(crate) async fn invoke_void(&self, action: &str, params: Option<serde_json::Value>) -> Result<()> {
        let body = RequestBody::new(action, params);
        let response = self
            .client
            .post(self.endpoint_url())
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json::<Response<serde_json::Value>>()
            .await?;

        response.into_void_result()
    }
}
