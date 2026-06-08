use crate::anki::api::{Endpoint, params};

pub struct ModelFieldsOnTemplates {
    model_name: String,
}

pub struct ModelFieldsOnTemplatesBuilder {
    model_name: Option<String>,
}

impl ModelFieldsOnTemplates {
    pub fn builder() -> ModelFieldsOnTemplatesBuilder {
        ModelFieldsOnTemplatesBuilder { model_name: None }
    }
}

impl ModelFieldsOnTemplatesBuilder {
    pub fn model_name(mut self, model_name: impl Into<String>) -> Self {
        self.model_name = Some(model_name.into());
        self
    }

    pub fn build(self) -> anyhow::Result<ModelFieldsOnTemplates> {
        Ok(ModelFieldsOnTemplates {
            model_name: self
                .model_name
                .ok_or_else(|| anyhow::anyhow!("model_name is required"))?,
        })
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Params {
    model_name: String,
}

type TemplateFields = Vec<Vec<String>>;

impl Endpoint for ModelFieldsOnTemplates {
    fn action(&self) -> &'static str {
        "modelFieldsOnTemplates"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            model_name: self.model_name.clone(),
        })
    }
}
