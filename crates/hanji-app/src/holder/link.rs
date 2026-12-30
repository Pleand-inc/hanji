use std::time::{Duration, Instant};

use hanji_protocol::closing::{Closing, Reason as Closed, SpokenByTheHolder};
use hanji_protocol::first::{FirstAnswer, HolderNumber};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::kind::FIRST_VERSION_WITH_THE_QUICK_TERMINAL;
use hanji_protocol::numbers::{Numbering, RequestNumber, TerminalNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::{FromViewer, ReadHistory};
use hanji_system::Interests;

use crate::holder::installation::{Failure, Installation};
use crate::holder::line::Line;
use crate::holder::sent::{Sent, has_the_request};
use crate::holder::starting::Starting;
use crate::holder::taking_over::{Outcome, TakingOver, is_newer};
use crate::without_a_holder::Reason;

const LONGEST_WAIT_FOR_A_FIRST_ANSWER: Duration = Duration::from_secs(5);
const TIME_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(50);
const REST_AFTER_A_FAILED_TRY: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cause {
    AskedFor,
    Loss,
    Handover,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Happened {
    Attached {
        cause: Cause,
        is_another_holder: bool,
    },
    Told(FromHolder),
    Lost,
    HandedOver,
    CannotBeUsed(Reason),
    TheOldVersionGoesOn,
}

#[derive(Debug)]
struct Try {
    cause: Cause,
    starting: Starting,
    line: Option<Line>,
    looks_at: Instant,
    gives_up_at: Instant,
}

#[derive(Debug)]
enum Step {
    GoesOn,
    Attached(Line, FirstAnswer),
    NoVersionIsCommon(SpokenByTheHolder),
    Failed(Reason),
}

impl Try {
    fn from(now: Instant, cause: Cause) -> Self {
        Self {
            cause,
            starting: Starting::NotYet,
            line: None,
            looks_at: now,
            gives_up_at: now + LONGEST_WAIT_FOR_A_FIRST_ANSWER,
        }
    }

    fn advance(&mut self, (installation, version): (&Installation, &str), now: Instant) -> Step {
        let step = match self.line.take() {
            None if now < self.looks_at.min(self.gives_up_at) => Step::GoesOn,
            None => self.look_for_the_holder((installation, version), now),
            Some(line) => self.hear(line, now),
        };
        if now >= self.gives_up_at && matches!(step, Step::GoesOn) {
            return Step::Failed(if installation.has_its_program() {
                Reason::HolderNotStarted
            } else {
                Reason::ProgramMissing
            });
        }
        step
    }

    fn look_for_the_holder(
        &mut self,
        (installation, version): (&Installation, &str),
        now: Instant,
    ) -> Step {
        self.looks_at = now + TIME_BETWEEN_TWO_LOOKS;
        if let Ok(line) = Line::to_the_socket(&installation.socket(), (Purpose::Attach, version)) {
            return self.hear(line, now);
        }
        if self.cause == Cause::Handover {
            return Step::GoesOn;
        }
        let is_the_last_look = now >= self.gives_up_at;
        self.starting
            .advance((installation, version), is_the_last_look)
            .map_or_else(Step::Failed, |()| Step::GoesOn)
    }

    fn hear(&mut self, mut line: Line, now: Instant) -> Step {
        line.move_what_can_move();
        match line.told() {
            Ok(Some(FromHolder::FirstAnswer(answer))) => return Step::Attached(line, answer),
            Ok(Some(FromHolder::Closing(Closing { reason, .. }))) => {
                if let Closed::VersionNotCommon(spoken) = reason {
                    return Step::NoVersionIsCommon(spoken);
                }
                if reason == Closed::TooManyViewers {
                    return Step::Failed(Reason::TooManyViewers);
                }
                eprintln!("hanji-app: the holder did not take the app: {reason}");
            }
            Ok(Some(_)) => eprintln!("hanji-app: the holder began with another message"),
            Ok(None) if line.is_ended() => {}
            Ok(None) => self.line = Some(line),
            Err(failure) => eprintln!("hanji-app: {failure}"),
        }
        self.looks_at = now + TIME_BETWEEN_TWO_LOOKS;
        Step::GoesOn
    }
}

#[derive(Debug)]
enum Stage {
    Rests,
    Tries(Try),
    Attached(Line),
}

#[derive(Debug)]
pub struct Link {
    installation: Installation,
    version: String,
    stage: Stage,
    sent: Sent,
    waiting: Vec<FromViewer>,
    last_request: u64,
    holder: Option<HolderNumber>,
    agreed_version: Option<u16>,
    taking_over: Option<TakingOver>,
    asked_to_take_over: bool,
}

impl Link {
    #[must_use]
    pub fn of(installation: Installation, version: &str) -> Self {
        Self {
            installation,
            version: version.to_owned(),
            stage: Stage::Rests,
            sent: Sent::default(),
            waiting: Vec::new(),
            last_request: 0,
            holder: None,
            agreed_version: None,
            taking_over: None,
            asked_to_take_over: false,
        }
    }

    #[must_use]
    pub fn anew(&self) -> Self {
        Self::of(self.installation.clone(), &self.version)
    }

    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    #[must_use]
    pub const fn agreed_version(&self) -> Option<u16> {
        self.agreed_version
    }

    pub fn try_to_attach(&mut self, now: Instant) {
        if let Stage::Rests = self.stage {
            self.stage = Stage::Tries(Try::from(now, Cause::AskedFor));
            self.asked_to_take_over = self.taking_over.is_some();
        }
    }

    #[must_use]
    pub fn is_attached(&self) -> bool {
        matches!(self.stage, Stage::Attached(_))
    }

    #[must_use]
    pub fn knows_the_quick_terminal(&self) -> bool {
        self.agreed_version
            .is_some_and(|version| version >= FIRST_VERSION_WITH_THE_QUICK_TERMINAL)
    }

    #[must_use]
    pub fn brings_a_newer_holder(&self) -> bool {
        self.taking_over.is_some()
    }

    #[must_use]
    pub fn takes_input(&self) -> bool {
        match &self.stage {
            Stage::Attached(_) => true,
            Stage::Tries(tried) => tried.cause == Cause::Handover,
            Stage::Rests => false,
        }
    }

    pub fn next_request(&mut self) -> RequestNumber {
        self.last_request += 1;
        RequestNumber(self.last_request)
    }

    pub fn send(&mut self, message: FromViewer) {
        if !self.takes_input() {
            return;
        }
        let Stage::Attached(line) = &mut self.stage else {
            self.waiting.push(message);
            return;
        };
        match message.to_bytes() {
            Ok(bytes) => {
                line.put(&bytes);
                self.sent.keep(message);
            }
            Err(cause) => eprintln!("hanji-app: a message was not written: {cause}"),
        }
        if self.sent.has_to_ask_what_was_handled() {
            let request = self.next_request();
            self.send(FromViewer::ReadHistory(ReadHistory {
                request,
                terminal: TerminalNumber(0),
                numbering: Numbering(0),
                first_row: 0,
                count: 0,
            }));
        }
    }

    #[must_use]
    pub fn sends_later(&self, request: RequestNumber) -> bool {
        has_the_request(&self.waiting, request)
    }

    pub fn send_what_waits(&mut self) {
        for message in std::mem::take(&mut self.waiting) {
            self.send(message);
        }
    }

    pub fn leave_once_it_has_sent(self, by: Instant) {
        match self.stage {
            Stage::Attached(line) => line.close_once_it_has_sent(by),
            Stage::Rests | Stage::Tries(_) => {}
        }
    }

    pub fn interests(&self) -> Interests {
        let line = match &self.stage {
            Stage::Rests => None,
            Stage::Tries(tried) => tried.line.as_ref(),
            Stage::Attached(line) => Some(line),
        };
        let taking_over = self.taking_over.as_ref().and_then(TakingOver::line);
        let mut interests = Interests::default();
        for line in line.into_iter().chain(taking_over) {
            interests.extend(line.interests());
        }
        interests
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        let of_the_try = match &self.stage {
            Stage::Rests | Stage::Attached(_) => None,
            Stage::Tries(tried) if tried.line.is_some() => Some(tried.gives_up_at),
            Stage::Tries(tried) => Some(tried.looks_at),
        };
        let taking_over = self.taking_over.as_ref().and_then(TakingOver::next_change);
        of_the_try.into_iter().chain(taking_over).min()
    }

    pub fn advance(&mut self, now: Instant) -> Vec<Happened> {
        let mut happened = Vec::new();
        match std::mem::replace(&mut self.stage, Stage::Rests) {
            Stage::Rests => {}
            Stage::Tries(tried) => happened.extend(self.advance_the_try(tried, now)),
            Stage::Attached(line) => self.hear(line, (&mut happened, now)),
        }
        if let Some(mut taking_over) = self.taking_over.take() {
            let rests = matches!(self.stage, Stage::Rests);
            match taking_over.advance((&self.installation, &self.version), now) {
                Outcome::GoesOn => self.taking_over = Some(taking_over),
                Outcome::TakesOver if rests => {
                    self.stage = Stage::Tries(Try::from(now, Cause::AskedFor));
                }
                Outcome::WasRefused if !rests => happened.push(Happened::TheOldVersionGoesOn),
                Outcome::TakesOver | Outcome::WasRefused => {}
            }
        }
        happened
    }

    fn advance_the_try(&mut self, mut tried: Try, now: Instant) -> Vec<Happened> {
        match tried.advance((&self.installation, &self.version), now) {
            Step::GoesOn => {
                self.stage = Stage::Tries(tried);
                Vec::new()
            }
            Step::Attached(line, answer) => {
                self.stage = Stage::Attached(line);
                self.note_the_first_answer(&answer, (tried.cause, now))
            }
            Step::NoVersionIsCommon(spoken) => {
                let happened = self.end_a_try((tried.cause, Reason::VersionNotCommon), now);
                if is_newer(&self.version, &spoken.version_of_the_holder)
                    && !self.asked_to_take_over
                    && let Err(failure) = self.bring_the_newer_holder(now)
                {
                    eprintln!("hanji-app: {failure}");
                }
                happened
            }
            Step::Failed(reason) => self.end_a_try((tried.cause, reason), now),
        }
    }

    fn bring_the_newer_holder(&mut self, now: Instant) -> Result<(), Failure> {
        self.asked_to_take_over = true;
        self.installation.lay_the_new_version_ready()?;
        self.taking_over = Some(TakingOver::from(now));
        Ok(())
    }

    fn end_a_try(&mut self, (cause, reason): (Cause, Reason), now: Instant) -> Vec<Happened> {
        let may_change_by_itself = match reason {
            Reason::HolderNotStarted | Reason::ProgramMissing => true,
            Reason::HolderSwitchedOff | Reason::VersionNotCommon | Reason::TooManyViewers => false,
        };
        let mut happened = Vec::new();
        if cause == Cause::Handover {
            self.forget_what_was_sent();
            happened.push(Happened::Lost);
        }
        if cause != Cause::AskedFor && may_change_by_itself {
            let start = now + REST_AFTER_A_FAILED_TRY;
            self.stage = Stage::Tries(Try::from(start, Cause::Loss));
        } else {
            happened.push(Happened::CannotBeUsed(reason));
        }
        happened
    }

    fn forget_what_was_sent(&mut self) {
        self.sent = Sent::default();
        self.waiting.clear();
        self.taking_over = None;
    }

    fn note_the_first_answer(
        &mut self,
        answer: &FirstAnswer,
        (cause, now): (Cause, Instant),
    ) -> Vec<Happened> {
        let is_another_holder = self.holder != Some(answer.number_of_the_holder);
        self.holder = Some(answer.number_of_the_holder);
        self.agreed_version = Some(answer.agreed_version);
        if is_another_holder {
            self.waiting.clear();
        }
        let mut happened = vec![Happened::Attached {
            cause,
            is_another_holder,
        }];
        if !is_newer(&self.version, &answer.version_of_the_holder) {
            return happened;
        }
        if !self.asked_to_take_over {
            if let Err(failure) = self.bring_the_newer_holder(now) {
                eprintln!("hanji-app: {failure}");
                happened.push(Happened::TheOldVersionGoesOn);
            }
        } else if cause == Cause::Handover {
            happened.push(Happened::TheOldVersionGoesOn);
        }
        happened
    }

    fn hear(&mut self, mut line: Line, (happened, now): (&mut Vec<Happened>, Instant)) {
        line.move_what_can_move();
        loop {
            match line.told() {
                Ok(Some(FromHolder::Closing(closing))) => {
                    self.end_the_line(&closing, (happened, now));
                    return;
                }
                Ok(Some(told)) => {
                    self.note_what_was_answered(&told);
                    happened.push(Happened::Told(told));
                }
                Ok(None) if line.is_ended() => break,
                Ok(None) => {
                    self.stage = Stage::Attached(line);
                    return;
                }
                Err(failure) => {
                    eprintln!("hanji-app: {failure}");
                    break;
                }
            }
        }
        self.begin_after_a_loss((happened, now));
    }

    fn note_what_was_answered(&mut self, told: &FromHolder) {
        let request = match told {
            FromHolder::Answer(answer) => answer.request,
            FromHolder::History(history) => history.request,
            FromHolder::FirstAnswer(_)
            | FromHolder::Tabs(_)
            | FromHolder::Terminal(_)
            | FromHolder::TerminalInADistribution(_)
            | FromHolder::Bell(_)
            | FromHolder::Clipboard(_)
            | FromHolder::Screen(_)
            | FromHolder::InputRefused(_)
            | FromHolder::SizeRefused(_)
            | FromHolder::Records(_)
            | FromHolder::Closing(_) => return,
        };
        self.sent.note_the_answer_to(request);
    }

    fn end_the_line(&mut self, closing: &Closing, (happened, now): (&mut Vec<Happened>, Instant)) {
        if closing.reason != Closed::HandedOver {
            eprintln!("hanji-app: the holder closed the line: {}", closing.reason);
            self.begin_after_a_loss((happened, now));
            return;
        }
        let sent = std::mem::take(&mut self.sent);
        self.waiting = sent.left_after(closing.handled_messages);
        self.stage = Stage::Tries(Try::from(now, Cause::Handover));
        happened.push(Happened::HandedOver);
    }

    fn begin_after_a_loss(&mut self, (happened, now): (&mut Vec<Happened>, Instant)) {
        self.forget_what_was_sent();
        self.stage = Stage::Tries(Try::from(now, Cause::Loss));
        happened.push(Happened::Lost);
    }
}
