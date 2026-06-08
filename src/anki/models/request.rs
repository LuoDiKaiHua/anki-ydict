use serde::Serialize;

use super::version::API_VERSION;

#[derive(Debug, Serialize)]
pub(crate) struct RequestBody<'a> {
    pub(crate) action: &'a str,
    pub(crate) version: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) params: Option<serde_json::Value>,
}

impl<'a> RequestBody<'a> {
    pub(crate) fn new(action: &'a str, params: Option<serde_json::Value>) -> Self {
        Self {
            action,
            version: API_VERSION,
            params,
        }
    }
}
