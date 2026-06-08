use crate::anki::api::Endpoint;

pub struct ModelNames;

impl Endpoint for ModelNames {
    fn action(&self) -> &'static str {
        "modelNames"
    }
}
