use crate::anki::api::Endpoint;

pub struct GuiShowAnswer;

impl Endpoint for GuiShowAnswer {
    fn action(&self) -> &'static str {
        "guiShowAnswer"
    }
}
