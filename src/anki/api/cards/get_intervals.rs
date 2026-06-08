use crate::anki::api::{Endpoint, params};
use crate::anki::models::CardId;

pub struct GetIntervals {
    cards: Vec<CardId>,
    complete: bool,
}

pub struct GetIntervalsBuilder {
    cards: Option<Vec<CardId>>,
    complete: bool,
}

impl GetIntervals {
    pub fn builder() -> GetIntervalsBuilder {
        GetIntervalsBuilder {
            cards: None,
            complete: false,
        }
    }
}

impl GetIntervalsBuilder {
    pub fn cards(mut self, cards: Vec<CardId>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn complete(mut self, complete: bool) -> Self {
        self.complete = complete;
        self
    }

    pub fn build(self) -> anyhow::Result<GetIntervals> {
        Ok(GetIntervals {
            cards: self.cards.unwrap_or_default(),
            complete: self.complete,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    cards: Vec<CardId>,
    #[serde(skip_serializing_if = "is_false")]
    complete: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl Endpoint for GetIntervals {
    fn action(&self) -> &'static str {
        "getIntervals"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            cards: self.cards.clone(),
            complete: self.complete,
        })
    }
}
