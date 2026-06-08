use crate::anki::api::{Endpoint, params};
use crate::anki::models::NoteInput;

pub struct CanAddNotes {
    notes: Vec<NoteInput>,
}

pub struct CanAddNotesBuilder {
    notes: Vec<NoteInput>,
}

impl CanAddNotes {
    pub fn builder() -> CanAddNotesBuilder {
        CanAddNotesBuilder { notes: Vec::new() }
    }
}

impl CanAddNotesBuilder {
    pub fn note(mut self, note: NoteInput) -> Self {
        self.notes.push(note);
        self
    }

    pub fn notes(mut self, notes: Vec<NoteInput>) -> Self {
        self.notes = notes;
        self
    }

    pub fn build(self) -> CanAddNotes {
        CanAddNotes { notes: self.notes }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    notes: Vec<NoteInput>,
}

impl Endpoint for CanAddNotes {
    fn action(&self) -> &'static str {
        "canAddNotes"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            notes: self.notes.clone(),
        })
    }
}
