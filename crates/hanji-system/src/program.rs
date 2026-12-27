use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum End {
    Status(i32),
    Signal(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stop {
    InTheBackground,
    InTheForeground,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    Stopped(Stop),
    Ended(End),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WayToEnd {
    HangUp,
    Kill,
}
