use crate::anki::api::Endpoint;

pub struct GuiCurrentCard;

impl Endpoint for GuiCurrentCard {
    fn action(&self) -> &'static str {
        "guiCurrentCard"
    }
}
