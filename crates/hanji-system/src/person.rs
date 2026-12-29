use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub home: PathBuf,
    pub shell: PathBuf,
}
