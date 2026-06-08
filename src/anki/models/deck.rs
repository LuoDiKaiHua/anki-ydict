use serde::{Deserialize, Serialize};

use super::id::ConfigId;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckConfig {
    pub lapse: LapseConfig,
    #[serde(rename = "dyn")]
    pub dyn_: bool,
    pub autoplay: bool,
    #[serde(rename = "mod")]
    pub mod_: u64,
    pub id: ConfigId,
    pub max_taken: u32,
    pub new: NewConfig,
    pub name: String,
    pub rev: RevConfig,
    pub timer: u32,
    pub replayq: bool,
    pub usn: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LapseConfig {
    pub leech_fails: u32,
    pub delays: Vec<u32>,
    pub min_int: u32,
    pub leech_action: u32,
    pub mult: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewConfig {
    pub bury: bool,
    pub order: u32,
    pub initial_factor: u32,
    pub per_day: u32,
    pub delays: Vec<u32>,
    pub separate: bool,
    pub ints: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevConfig {
    pub bury: bool,
    pub ivl_fct: f64,
    pub ease4: f64,
    pub max_ivl: u32,
    pub per_day: u32,
    pub min_space: u32,
    pub fuzz: f64,
}
