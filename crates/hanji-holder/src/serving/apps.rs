use std::collections::BTreeSet;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use hanji_trust::{ActNumber, BYTES_OF_A_NUMBER, GroupKind};

use super::line::Line;

const LIFE_OF_A_NUMBER: Duration = Duration::from_mins(1);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct AppNumber(pub u64);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Topic {
    OwnKeys,
    PersonalRecord,
    OrganisationRecord,
    LetIn,
    IsOpen,
    Attached,
    Removals,
    TrustOnDisk,
    LogOfAccess,
    RelayOfThePersonalGroup,
    RelayOfTheOrganisation,
}

impl Topic {
    pub const ALL: [Self; 11] = [
        Self::OwnKeys,
        Self::PersonalRecord,
        Self::OrganisationRecord,
        Self::LetIn,
        Self::IsOpen,
        Self::Attached,
        Self::Removals,
        Self::TrustOnDisk,
        Self::LogOfAccess,
        Self::RelayOfThePersonalGroup,
        Self::RelayOfTheOrganisation,
    ];

    pub const fn record_of(kind: GroupKind) -> Self {
        match kind {
            GroupKind::Personal => Self::PersonalRecord,
            GroupKind::Organisation => Self::OrganisationRecord,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Given {
    number: ActNumber,
    at: Instant,
    at_milliseconds: u64,
}

impl Given {
    pub fn draw(at: Instant, at_milliseconds: u64) -> Result<Self, getrandom::Error> {
        let mut bytes = [0; BYTES_OF_A_NUMBER];
        getrandom::fill(&mut bytes)?;
        Ok(Self {
            number: ActNumber::from_bytes(bytes),
            at,
            at_milliseconds,
        })
    }

    pub const fn number(&self) -> ActNumber {
        self.number
    }

    pub fn holds_for(&self, number: ActNumber, (now, milliseconds): (Instant, u64)) -> bool {
        let awake = now.saturating_duration_since(self.at);
        let with_the_sleep = milliseconds.saturating_sub(self.at_milliseconds);
        self.number == number
            && awake.max(Duration::from_millis(with_the_sleep)) <= LIFE_OF_A_NUMBER
    }
}

#[derive(Debug)]
pub struct App {
    pub line: Line,
    pub given: Option<Given>,
    pub untold: BTreeSet<Topic>,
    pub has_unheard: bool,
}

impl App {
    pub fn over(stream: UnixStream) -> Self {
        Self {
            line: Line::over(stream),
            given: None,
            untold: Topic::ALL.into(),
            has_unheard: false,
        }
    }

    pub fn has_something_to_say(&self) -> bool {
        self.line.has_unsent() || !self.untold.is_empty()
    }

    pub fn may_be_heard(&self) -> bool {
        !self.line.is_over() && !self.has_unheard && !self.line.has_unsent()
    }

    pub fn is_gone(&self, now: Instant) -> bool {
        (self.line.is_over() && !self.has_unheard)
            || self.line.is_given_up_at().is_some_and(|until| now >= until)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::Given;

    #[test]
    fn a_number_holds_for_a_minute_of_either_clock_and_for_itself_alone() {
        let now = Instant::now();
        let given = Given::draw(now, 1_000).unwrap();
        let holds_after = |awake, with_the_sleep: u64| {
            let moment = (now + Duration::from_secs(awake), 1_000 + with_the_sleep);
            given.holds_for(given.number(), moment)
        };
        assert!(holds_after(60, 60_000));
        assert!(!holds_after(61, 60_000));
        assert!(!holds_after(1, 61_000));
        let other = Given::draw(now, 1_000).unwrap();
        assert!(!given.holds_for(other.number(), (now, 1_000)));
    }
}
