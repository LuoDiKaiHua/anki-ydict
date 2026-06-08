use crate::anki::api::Endpoint;

pub struct GetTags;

impl Endpoint for GetTags {
    fn action(&self) -> &'static str {
        "getTags"
    }
}
