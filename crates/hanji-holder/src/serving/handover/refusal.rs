use hanji_protocol::closing::Reason;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    Busy,
    NewVersionMissing,
    StateNotWritten,
    NoMemory,
    TimedOut,
    StateNotRead,
    TrialFailed,
}

impl Refusal {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Busy => "busy",
            Self::NewVersionMissing => "new-version-missing",
            Self::StateNotWritten => "state-not-written",
            Self::NoMemory => "no-memory",
            Self::TimedOut => "handover-timed-out",
            Self::StateNotRead => "state-not-read",
            Self::TrialFailed => "trial-failed",
        }
    }

    pub const fn reason(self) -> Reason {
        match self {
            Self::Busy => Reason::Busy,
            Self::NewVersionMissing => Reason::NewVersionMissing,
            Self::StateNotWritten => Reason::StateNotWritten,
            Self::NoMemory => Reason::NoMemory,
            Self::TimedOut => Reason::HandoverTimedOut,
            Self::StateNotRead => Reason::StateNotRead,
            Self::TrialFailed => Reason::TrialFailed,
        }
    }
}
