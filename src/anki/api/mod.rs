use anyhow::Result;
use async_trait::async_trait;
use serde::{Serialize, de::DeserializeOwned};

use crate::anki::AnkiClient;

pub mod cards;
pub mod decks;
pub mod graphical;
pub mod media;
pub mod misc;
pub mod model_types;
pub mod notes;

pub trait Endpoint {
    fn action(&self) -> &'static str;

    fn params_json(&self) -> Option<serde_json::Value> {
        None
    }
}

#[async_trait]
pub trait AsyncQuery<T>: Endpoint + Send + Sync
where
    T: DeserializeOwned + Send,
{
    async fn query_async(&self, client: &AnkiClient) -> Result<T>;
}

#[async_trait]
pub trait AsyncVoidQuery: Endpoint + Send + Sync {
    async fn query_void_async(&self, client: &AnkiClient) -> Result<()>;
}

pub(crate) fn params<P: Serialize>(params: P) -> Option<serde_json::Value> {
    Some(serde_json::to_value(params).expect("params should serialize"))
}

#[async_trait]
impl<E, T> AsyncQuery<T> for E
where
    E: Endpoint + Send + Sync,
    T: DeserializeOwned + Send,
{
    async fn query_async(&self, client: &AnkiClient) -> Result<T> {
        client.invoke(self.action(), self.params_json()).await
    }
}

#[async_trait]
impl<E> AsyncVoidQuery for E
where
    E: Endpoint + Send + Sync,
{
    async fn query_void_async(&self, client: &AnkiClient) -> Result<()> {
        client.invoke_void(self.action(), self.params_json()).await
    }
}
