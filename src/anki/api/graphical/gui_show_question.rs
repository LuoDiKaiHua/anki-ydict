use crate::anki::api::Endpoint;

pub struct GuiShowQuestion;

impl Endpoint for GuiShowQuestion {
    fn action(&self) -> &'static str {
        "guiShowQuestion"
    }
}
