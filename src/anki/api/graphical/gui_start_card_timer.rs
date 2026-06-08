use crate::anki::api::Endpoint;

pub struct GuiStartCardTimer;

impl Endpoint for GuiStartCardTimer {
    fn action(&self) -> &'static str {
        "guiStartCardTimer"
    }
}
