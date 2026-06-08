use crate::anki::api::Endpoint;

pub struct Version;

impl Endpoint for Version {
    fn action(&self) -> &'static str {
        "version"
    }
}
