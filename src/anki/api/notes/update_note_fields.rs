use crate::anki::api::{Endpoint, params};
use crate::anki::models::NoteUpdate;

pub struct UpdateNoteFields {
    note: NoteUpdate,
}

pub struct UpdateNoteFieldsBuilder {
    note: Option<NoteUpdate>,
}

impl UpdateNoteFields {
    pub fn builder() -> UpdateNoteFieldsBuilder {
        UpdateNoteFieldsBuilder { note: None }
    }
}

impl UpdateNoteFieldsBuilder {
    pub fn note(mut self, note: NoteUpdate) -> Self {
        self.note = Some(note);
        self
    }

    pub fn build(self) -> anyhow::Result<UpdateNoteFields> {
        Ok(UpdateNoteFields {
            note: self.note.ok_or_else(|| anyhow::anyhow!("note is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    note: NoteUpdate,
}

impl Endpoint for UpdateNoteFields {
    fn action(&self) -> &'static str {
        "updateNoteFields"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            note: self.note.clone(),
        })
    }
}
