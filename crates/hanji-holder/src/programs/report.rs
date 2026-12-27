use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::failure::Reason;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Outcome {
    Runs,
    Fails(Reason),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Report {
    pub socket: PathBuf,
    pub secret: String,
    pub outcome: Outcome,
}
