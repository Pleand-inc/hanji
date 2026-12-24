use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::failure::Reason;
use super::open_files::OpenFiles;
use super::wanted::{Command, Wanted};

pub const ORDER: &str = "HANJI_START";
pub const PROGRAM_OF_THE_HELPER: &str = "HANJI_START_PROGRAM";

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WayBack {
    pub socket: PathBuf,
    pub secret: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ShellOrder {
    pub way_back: WayBack,
    pub helper: PathBuf,
    pub open_files: OpenFiles,
    pub folder: String,
    pub wanted: Wanted,
    pub agent_secret: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CommandOrder {
    pub way_back: WayBack,
    pub folder: PathBuf,
    pub home: PathBuf,
    pub command: Command,
}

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

impl WayBack {
    pub fn report(self, outcome: Outcome) -> Report {
        Report {
            socket: self.socket,
            secret: self.secret,
            outcome,
        }
    }
}
