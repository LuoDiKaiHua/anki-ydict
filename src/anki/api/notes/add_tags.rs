use crate::anki::api::{Endpoint, params};
use crate::anki::models::NoteId;

pub struct AddTags {
    notes: Vec<NoteId>,
    tags: String,
}

pub struct AddTagsBuilder {
    notes: Option<Vec<NoteId>>,
    tags: Option<String>,
}

impl AddTags {
    pub fn builder() -> AddTagsBuilder {
        AddTagsBuilder {
            notes: None,
            tags: None,
        }
    }
}

impl AddTagsBuilder {
    pub fn notes(mut self, notes: Vec<NoteId>) -> Self {
        self.notes = Some(notes);
        self
    }

    pub fn tags(mut self, tags: impl Into<String>) -> Self {
        self.tags = Some(tags.into());
        self
    }

    pub fn build(self) -> anyhow::Result<AddTags> {
        Ok(AddTags {
            notes: self.notes.unwrap_or_default(),
            tags: self.tags.ok_or_else(|| anyhow::anyhow!("tags is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    notes: Vec<NoteId>,
    tags: String,
}

impl Endpoint for AddTags {
    fn action(&self) -> &'static str {
        "addTags"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            notes: self.notes.clone(),
            tags: self.tags.clone(),
        })
    }
}
