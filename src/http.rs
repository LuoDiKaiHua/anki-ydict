use anyhow::{Context, Result};
use reqwest::{
    Client, Proxy,
    header::{CONNECTION, HeaderMap, HeaderValue},
};

#[derive(Debug, Clone, Default)]
pub struct HttpClientOptions {
    pub proxy: Option<String>,
    pub no_proxy: bool,
}

impl HttpClientOptions {
    pub fn build(&self) -> Result<Client> {
        self.build_with_user_agent(None)
    }

    pub fn build_with_user_agent(&self, user_agent: Option<&str>) -> Result<Client> {
        let mut builder = Client::builder();

        if let Some(user_agent) = user_agent {
            builder = builder.user_agent(user_agent);
        }

        if self.no_proxy {
            builder = builder.no_proxy();
        } else if let Some(proxy_url) = &self.proxy {
            let proxy = Proxy::all(proxy_url.trim()).with_context(|| format!("invalid proxy URL: {proxy_url}"))?;
            builder = builder.proxy(proxy);
        }

        builder.build().map_err(Into::into)
    }

    /// 本地服务直连，忽略系统代理（用于 AnkiConnect）。
    pub fn build_direct(&self) -> Result<Client> {
        let mut headers = HeaderMap::new();
        headers.insert(CONNECTION, HeaderValue::from_static("close"));

        Client::builder()
            .no_proxy()
            .pool_max_idle_per_host(0)
            .default_headers(headers)
            .build()
            .map_err(Into::into)
    }
}
