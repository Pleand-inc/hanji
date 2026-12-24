use hanji_protocol::answer::Refusal;

use super::commands::Plan;
use super::terminal::Starting;
use crate::programs::Reason;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StartFailure {
    FolderMissing,
    CommandMissing,
    ShellNotStarted,
    StartTimedOut,
    NoTerminal,
    NoMemory,
    SizeRefused,
}

impl From<Reason> for StartFailure {
    fn from(reason: Reason) -> Self {
        match reason {
            Reason::FolderMissing => Self::FolderMissing,
            Reason::CommandMissing => Self::CommandMissing,
            Reason::ShellNotStarted => Self::ShellNotStarted,
            Reason::StartTimedOut => Self::StartTimedOut,
            Reason::NoTerminal => Self::NoTerminal,
        }
    }
}

impl StartFailure {
    pub(super) fn refusal(self, plan: &Plan, start: &Starting) -> Refusal {
        match self {
            Self::FolderMissing => Refusal::FolderMissing {
                folder: plan.folder.clone(),
            },
            Self::CommandMissing => start
                .program
                .clone()
                .map_or(Refusal::ShellNotStarted, |program| {
                    Refusal::CommandMissing { program }
                }),
            Self::ShellNotStarted => Refusal::ShellNotStarted,
            Self::StartTimedOut => Refusal::StartTimedOut,
            Self::NoTerminal => Refusal::NoTerminal,
            Self::NoMemory => Refusal::NoMemory,
            Self::SizeRefused => Refusal::SizeRefused,
        }
    }
}
