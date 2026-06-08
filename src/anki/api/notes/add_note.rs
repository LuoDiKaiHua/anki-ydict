use crate::anki::api::{Endpoint, params};
use crate::anki::models::NoteInput;

pub struct AddNote {
    note: NoteInput,
}

pub struct AddNoteBuilder {
    note: Option<NoteInput>,
}

impl AddNote {
    pub fn builder() -> AddNoteBuilder {
        AddNoteBuilder { note: None }
    }
}

impl AddNoteBuilder {
    pub fn note(mut self, note: NoteInput) -> Self {
        self.note = Some(note);
        self
    }

    pub fn build(self) -> anyhow::Result<AddNote> {
        Ok(AddNote {
            note: self.note.ok_or_else(|| anyhow::anyhow!("note is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    note: NoteInput,
}

impl Endpoint for AddNote {
    fn action(&self) -> &'static str {
        "addNote"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            note: self.note.clone(),
        })
    }
}
