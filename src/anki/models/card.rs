use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{id::CardId, note::NoteFieldValue};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardInfo {
    pub answer: String,
    pub question: String,
    pub deck_name: String,
    pub model_name: String,
    pub field_order: u32,
    pub fields: HashMap<String, NoteFieldValue>,
    pub css: String,
    pub card_id: CardId,
    pub interval: i32,
    pub note: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentCardInfo {
    pub answer: String,
    pub question: String,
    pub deck_name: String,
    pub model_name: String,
    pub field_order: u32,
    pub fields: HashMap<String, NoteFieldValue>,
    pub card_id: CardId,
    pub buttons: Vec<u32>,
}
