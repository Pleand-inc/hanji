use std::fmt;

use serde::{Deserialize, Serialize};

use crate::numbers::{Numbering, RequestNumber, TabNumber, TerminalNumber};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum WouldStop {
    TheAgent,
    TheCommandInTheDrawer,
    Both,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Refusal {
    TerminalUnknown,
    AlreadyRunning,
    TooManyShown,
    SizeRefused,
    CountRefused,
    HistoryChanged(Numbering),
    FolderMissing { folder: String },
    CommandMissing { program: String },
    ShellNotStarted,
    StartTimedOut,
    NoTerminal,
    NoMemory,
    NeedsConfirmation(WouldStop),
    NoSuchTab,
    NoSuchPlace,
    NameTooLong,
    TooManyTabs,
    SessionRefused,
    TellRefused,
    TextTooLong,
    TextEmpty,
    SessionUnknown,
    NotRunning,
    StatusMissing,
    AgentBlocked,
    PasteNotMarked,
    InputFull,
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TerminalUnknown => "terminal-unknown",
            Self::AlreadyRunning => "already-running",
            Self::TooManyShown => "too-many-shown",
            Self::SizeRefused => "size-refused",
            Self::CountRefused => "count-refused",
            Self::HistoryChanged(_) => "history-changed",
            Self::FolderMissing { .. } => "folder-missing",
            Self::CommandMissing { .. } => "command-missing",
            Self::ShellNotStarted => "shell-not-started",
            Self::StartTimedOut => "start-timed-out",
            Self::NoTerminal => "no-terminal",
            Self::NoMemory => "no-memory",
            Self::NeedsConfirmation(_) => "needs-confirmation",
            Self::NoSuchTab => "no-such-tab",
            Self::NoSuchPlace => "no-such-place",
            Self::NameTooLong => "name-too-long",
            Self::TooManyTabs => "too-many-tabs",
            Self::SessionRefused => "session-refused",
            Self::TellRefused => "tell-refused",
            Self::TextTooLong => "text-too-long",
            Self::TextEmpty => "text-empty",
            Self::SessionUnknown => "session-unknown",
            Self::NotRunning => "not-running",
            Self::StatusMissing => "status-missing",
            Self::AgentBlocked => "agent-blocked",
            Self::PasteNotMarked => "paste-not-marked",
            Self::InputFull => "input-full",
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Outcome {
    Accepted,
    AcceptedWithTab(TabNumber),
    Refused(Refusal),
    AcceptedWithTerminal(TerminalNumber),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Answer {
    pub request: RequestNumber,
    pub outcome: Outcome,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum InputRefusal {
    InputFull,
    NotRunning,
}

impl fmt::Display for InputRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InputFull => "input-full",
            Self::NotRunning => "not-running",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct InputRefused {
    pub terminal: TerminalNumber,
    pub refusal: InputRefusal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SizeRefusal {
    SizeRefused,
}

impl fmt::Display for SizeRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::SizeRefused => "size-refused",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SizeRefused {
    pub terminal: TerminalNumber,
    pub refusal: SizeRefusal,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Records {
    Saved,
    NotSaved,
    SetAside { file: String },
}

impl fmt::Display for Records {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Saved => "saved",
            Self::NotSaved => "not-saved",
            Self::SetAside { .. } => "set-aside",
        })
    }
}
