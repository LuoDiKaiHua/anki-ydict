use crate::anki::api::Endpoint;

pub struct ModelNamesAndIds;

impl Endpoint for ModelNamesAndIds {
    fn action(&self) -> &'static str {
        "modelNamesAndIds"
    }
}
