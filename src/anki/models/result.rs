use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Response<T> {
    pub(crate) result: Option<T>,
    pub(crate) error: Option<String>,
}

impl<T> Response<T> {
    pub(crate) fn into_result(self) -> anyhow::Result<T> {
        if let Some(error) = self.error {
            anyhow::bail!("AnkiConnect error: {error}");
        }

        self.result
            .ok_or_else(|| anyhow::anyhow!("AnkiConnect response did not include a result"))
    }

    pub(crate) fn into_void_result(self) -> anyhow::Result<()> {
        if let Some(error) = self.error {
            anyhow::bail!("AnkiConnect error: {error}");
        }

        Ok(())
    }
}
