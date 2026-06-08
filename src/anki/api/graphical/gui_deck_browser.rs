use crate::anki::api::Endpoint;

pub struct GuiDeckBrowser;

impl Endpoint for GuiDeckBrowser {
    fn action(&self) -> &'static str {
        "guiDeckBrowser"
    }
}
