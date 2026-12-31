use std::time::{Duration, Instant};

use hanji_protocol::numbers::TerminalNumber;

use crate::drawing::notice::Side;

const TIME_OF_A_NOTICE: Duration = Duration::from_secs(6);
const INPUT_WAS_REFUSED: &str =
    "프로그램이 입력을 받지 않아서 보내지 못했어요. 잠시 뒤에 다시 시도해 주세요";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LastingState {
    TabsNotSaved,
    HolderLost,
    ConfigurationFailed,
    PartFailed,
    LinesLeftOut,
    KeyOfAnotherProgram,
    KeyWithoutUse,
    AnotherComputerCut,
    PersonIsAsked,
    DeviceAttached,
    RemovalNotAtTheRelay,
    ChangeNotTold,
    TrustNotSaved,
    AccessNotLogged,
    NewerVersionNeeded,
    RemovedFromAGroup,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reason {
    Happened {
        leaves_at: Instant,
    },
    InputWasRefused {
        by: TerminalNumber,
        leaves_at: Instant,
    },
    Lasts(LastingState),
}

impl Reason {
    fn leaves_at(self) -> Option<Instant> {
        match self {
            Self::Happened { leaves_at } | Self::InputWasRefused { leaves_at, .. } => {
                Some(leaves_at)
            }
            Self::Lasts(_) => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Notice {
    reason: Reason,
    text: String,
    side: Option<Side>,
    was_clicked_away: bool,
}

impl Notice {
    fn because_of(reason: Reason, text: String) -> Self {
        Self {
            reason,
            text,
            side: None,
            was_clicked_away: false,
        }
    }

    fn is_shown(&self, now: Instant) -> bool {
        self.reason
            .leaves_at()
            .map_or(!self.was_clicked_away, |leaves_at| now < leaves_at)
    }

    fn is_of(&self, state: LastingState) -> bool {
        self.reason == Reason::Lasts(state)
    }

    fn is_about_the_input_of(&self, terminal: TerminalNumber) -> bool {
        matches!(self.reason, Reason::InputWasRefused { by, .. } if by == terminal)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Notices {
    from_the_earliest: Vec<Notice>,
}

impl Notices {
    fn push(&mut self, notice: Notice) {
        for covered in &mut self.from_the_earliest {
            covered.side = None;
        }
        self.from_the_earliest.push(notice);
    }

    pub fn tell_what_happened(&mut self, text: String, now: Instant) {
        let leaves_at = now + TIME_OF_A_NOTICE;
        self.push(Notice::because_of(Reason::Happened { leaves_at }, text));
    }

    pub fn tell_that_input_was_refused(&mut self, by: TerminalNumber, now: Instant) {
        if self.tells_that_input_was_refused(by, now) {
            return;
        }
        let leaves_at = now + TIME_OF_A_NOTICE;
        self.push(Notice::because_of(
            Reason::InputWasRefused { by, leaves_at },
            INPUT_WAS_REFUSED.to_owned(),
        ));
    }

    #[must_use]
    pub fn tells_that_input_was_refused(&self, by: TerminalNumber, now: Instant) -> bool {
        self.from_the_earliest
            .iter()
            .any(|notice| notice.is_about_the_input_of(by) && notice.is_shown(now))
    }

    pub fn tell_that_it_lasts(&mut self, state: LastingState, text: String) {
        let told = self
            .from_the_earliest
            .iter_mut()
            .find(|notice| notice.is_of(state));
        if let Some(notice) = told {
            notice.text = text;
        } else {
            self.push(Notice::because_of(Reason::Lasts(state), text));
        }
    }

    pub fn tell_that_it_failed_again(&mut self, state: LastingState, text: String) {
        self.tell_that_it_ended(state);
        self.tell_that_it_lasts(state, text);
    }

    pub fn tell_that_it_ended(&mut self, state: LastingState) {
        self.from_the_earliest.retain(|notice| !notice.is_of(state));
    }

    pub fn forget_what_left(&mut self, now: Instant) {
        self.from_the_earliest
            .retain(|notice| notice.is_shown(now) || notice.was_clicked_away);
    }

    #[must_use]
    pub fn shown(&self, now: Instant) -> Option<&str> {
        self.from_the_earliest
            .iter()
            .rfind(|notice| notice.is_shown(now))
            .map(|notice| notice.text.as_str())
    }

    #[must_use]
    pub fn side_of_the_shown(&self, now: Instant) -> Option<Side> {
        self.from_the_earliest
            .iter()
            .rfind(|notice| notice.is_shown(now))?
            .side
    }

    pub fn put_the_shown_on(&mut self, side: Side, now: Instant) {
        let shown = self
            .from_the_earliest
            .iter_mut()
            .rfind(|notice| notice.is_shown(now));
        if let Some(notice) = shown {
            notice.side = Some(side);
        }
    }

    pub fn click_away(&mut self, now: Instant) {
        let shown = self
            .from_the_earliest
            .iter()
            .rposition(|notice| notice.is_shown(now));
        let Some(place) = shown else {
            return;
        };
        let clicked = self.from_the_earliest.remove(place);
        if clicked.reason.leaves_at().is_none() {
            self.from_the_earliest.insert(
                place,
                Notice {
                    was_clicked_away: true,
                    ..clicked
                },
            );
        }
    }

    #[must_use]
    pub fn next_change(&self, now: Instant) -> Option<Instant> {
        self.from_the_earliest
            .iter()
            .rfind(|notice| notice.is_shown(now))?
            .reason
            .leaves_at()
    }
}
