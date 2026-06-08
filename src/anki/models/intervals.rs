use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IntervalsResult {
    Latest(Vec<i32>),
    Complete(Vec<Vec<i32>>),
}
