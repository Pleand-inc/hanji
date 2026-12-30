use serde::{Deserialize, Serialize};

use crate::numbers::{Size, TerminalNumber};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum End {
    Status(i32),
    Signal(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum State {
    NotStarted,
    Starting,
    Running,
    Ended(End),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Status {
    Idle,
    Working,
    Done,
    Blocked,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BlockedBy {
    Permission,
    Question,
    Auth,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StatusRecord {
    pub id: Option<String>,
    pub status: Status,
    pub kind: Option<BlockedBy>,
    pub progress: Option<u8>,
    pub app: Option<String>,
    pub title: Option<String>,
    pub message: Option<String>,
    pub count_at_the_last_report: u64,
    pub count_at_the_present_status: u64,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Terminal {
    pub number: TerminalNumber,
    pub state: State,
    pub size: Option<Size>,
    pub title: Option<String>,
    pub records: Vec<StatusRecord>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TerminalInADistribution {
    pub terminal: Terminal,
    pub distribution: String,
}
