use crate::anki::api::{Endpoint, params};
use crate::anki::models::NoteInput;

pub struct AddNotes {
    notes: Vec<NoteInput>,
}

pub struct AddNotesBuilder {
    notes: Vec<NoteInput>,
}

impl AddNotes {
    pub fn builder() -> AddNotesBuilder {
        AddNotesBuilder { notes: Vec::new() }
    }
}

impl AddNotesBuilder {
    pub fn note(mut self, note: NoteInput) -> Self {
        self.notes.push(note);
        self
    }

    pub fn notes(mut self, notes: Vec<NoteInput>) -> Self {
        self.notes = notes;
        self
    }

    pub fn build(self) -> AddNotes {
        AddNotes { notes: self.notes }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    notes: Vec<NoteInput>,
}

impl Endpoint for AddNotes {
    fn action(&self) -> &'static str {
        "addNotes"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            notes: self.notes.clone(),
        })
    }
}
