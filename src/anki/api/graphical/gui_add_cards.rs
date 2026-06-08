use crate::anki::api::Endpoint;

pub struct GuiAddCards;

impl Endpoint for GuiAddCards {
    fn action(&self) -> &'static str {
        "guiAddCards"
    }
}
