use crate::anki::api::Endpoint;

pub struct GuiExitAnki;

impl Endpoint for GuiExitAnki {
    fn action(&self) -> &'static str {
        "guiExitAnki"
    }
}
