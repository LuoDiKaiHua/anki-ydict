use crate::anki::api::{Endpoint, params};

pub struct ModelFieldNames {
    model_name: String,
}

pub struct ModelFieldNamesBuilder {
    model_name: Option<String>,
}

impl ModelFieldNames {
    pub fn builder() -> ModelFieldNamesBuilder {
        ModelFieldNamesBuilder { model_name: None }
    }
}

impl ModelFieldNamesBuilder {
    pub fn model_name(mut self, model_name: impl Into<String>) -> Self {
        self.model_name = Some(model_name.into());
        self
    }

    pub fn build(self) -> anyhow::Result<ModelFieldNames> {
        Ok(ModelFieldNames {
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

impl Endpoint for ModelFieldNames {
    fn action(&self) -> &'static str {
        "modelFieldNames"
    }

    fn params_json(&self) -> Option<serde_json::Value> {
        params(Params {
            model_name: self.model_name.clone(),
        })
    }
}
