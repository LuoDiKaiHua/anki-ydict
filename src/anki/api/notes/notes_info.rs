use crate::anki::api::{Endpoint, params};
use crate::anki::models::NoteId;

pub struct NotesInfo {
    notes: Vec<NoteId>,
}

pub struct NotesInfoBuilder {
    notes: Option<Vec<NoteId>>,
}

impl NotesInfo {
    pub fn builder() -> NotesInfoBuilder {
        NotesInfoBuilder { notes: None }
    }
}

impl NotesInfoBuilder {
    pub fn notes(mut self, notes: Vec<NoteId>) -> Self {
        self.notes = Some(notes);
        self
    }

    pub fn build(self) -> anyhow::Result<NotesInfo> {
        Ok(NotesInfo {
            notes: self.notes.unwrap_or_default(),
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    notes: Vec<NoteId>,
}

impl Endpoint for NotesInfo {
    fn action(&self) -> &'static str {
        "notesInfo"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            notes: self.notes.clone(),
        })
    }
}
