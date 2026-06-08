use crate::anki::api::Endpoint;

pub struct Upgrade;

impl Endpoint for Upgrade {
    fn action(&self) -> &'static str {
        "upgrade"
    }
}
