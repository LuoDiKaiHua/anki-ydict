use crate::anki::api::Endpoint;

pub struct DeckNames;

impl Endpoint for DeckNames {
    fn action(&self) -> &'static str {
        "deckNames"
    }
}
