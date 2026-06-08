use crate::anki::api::Endpoint;

pub struct DeckNamesAndIds;

impl Endpoint for DeckNamesAndIds {
    fn action(&self) -> &'static str {
        "deckNamesAndIds"
    }
}
