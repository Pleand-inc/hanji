mod descriptors;
mod form;
mod giving_up;
mod places;
mod refusal;
mod shared;
mod taking_over;
mod trial;
mod without_reported_sessions;
mod without_texts;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hanji_protocol::closing::Reason;
use hanji_protocol::numbers::TerminalNumber;

use self::form::{StateToWrite, TerminalInTheState};
use self::places::{Places, SeenProgram};
use self::refusal::Refusal;
use self::trial::Trial;
use super::beginning::VERSION;
use super::connection::{Connection, Hearing};
use super::engine::Engine;
use super::holder::Holder;
use super::kept_engine::NotRead;
use super::waiting::{Interests, Ready};
use crate::log::{Event, HandoverStep};
use crate::programs;
use crate::tabs::ConnectionNumber;

pub use self::giving_up::TAKE_OVER;
pub use self::trial::{Answer, TRIAL, try_the_state};

const LONGEST_WRITING_AND_TRIAL: Duration = Duration::from_secs(10);
const LONGEST_SETTLING: Duration = Duration::from_secs(2);

#[derive(Debug)]
enum Step {
    WritesTheScreens,
    Tries(Trial),
    Settles,
}

#[derive(Debug)]
struct Handover {
    asker: ConnectionNumber,
    until: Instant,
    state: StateToWrite,
    tried: SeenProgram,
    step: Step,
}

#[derive(Debug)]
enum Broken {
    Refused(Refusal),
    NewVersionNotStarted(io::Error),
}

#[derive(Debug)]
pub struct HandingOn {
    pub(super) sizes_that_stay: BTreeSet<TerminalNumber>,
    folder: PathBuf,
    places: Places,
    words: Vec<OsString>,
    under_way: Option<Handover>,
}

impl From<Refusal> for Broken {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl HandingOn {
    pub fn from_the_folder(folder: &Path, words: Vec<OsString>) -> Self {
        Self {
            sizes_that_stay: BTreeSet::new(),
            folder: folder.to_path_buf(),
            places: Places::in_folder(folder),
            words,
            under_way: None,
        }
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn hands_over(&self) -> bool {
        self.handing_on.under_way.is_some()
    }

    pub(super) fn lets_nobody_in(&self) -> bool {
        self.handing_on
            .under_way
            .as_ref()
            .is_some_and(|handover| matches!(handover.step, Step::Settles))
    }

    pub(super) fn gather_the_handover(&self, interests: &mut Interests) {
        let Some(handover) = &self.handing_on.under_way else {
            return;
        };
        if let Some(asker) = self.connections.get(&handover.asker) {
            interests.wait_to_read(&asker.line);
        }
        match &handover.step {
            Step::Tries(trial) => {
                if let Some(says) = trial.descriptor() {
                    interests.wait_to_read(&says);
                }
            }
            Step::WritesTheScreens | Step::Settles => {}
        }
    }

    pub(super) fn wakes_for_the_handover_at(&self) -> Option<Instant> {
        let handover = self.handing_on.under_way.as_ref()?;
        let goes_on_at_once = match handover.step {
            Step::WritesTheScreens => true,
            Step::Tries(_) => false,
            Step::Settles => self.has_settled(),
        };
        Some(if goes_on_at_once {
            self.now
        } else {
            handover.until
        })
    }

    fn log_a_step(&mut self, step: HandoverStep) {
        self.log.write(Event::Handover {
            version: VERSION,
            step,
        });
    }

    fn log_a_fault(&mut self, result: &'static str, cause: &io::Error) {
        self.log.write(Event::RequestFailed {
            result,
            error: Some(cause.into()),
        });
    }

    fn state_is_not_written(&mut self, cause: &io::Error) -> Refusal {
        self.log_a_fault(Refusal::StateNotWritten.name(), cause);
        Refusal::StateNotWritten
    }

    pub(super) fn hand_over_for(&mut self, asker: ConnectionNumber) {
        self.log_a_step(HandoverStep::Asked);
        match self.begin_a_handover_for(asker) {
            Ok(handover) => {
                self.hold_the_connections(asker);
                self.handing_on.under_way = Some(handover);
            }
            Err(refusal) => self.refuse_the_handover(asker, refusal),
        }
    }

    fn begin_a_handover_for(&mut self, asker: ConnectionNumber) -> Result<Handover, Refusal> {
        if self.hands_over() || !self.programs.is_settled() {
            return Err(Refusal::Busy);
        }
        let tried = self
            .handing_on
            .places
            .next_that_lies_ready()
            .map_err(|cause| {
                self.log_a_fault(Refusal::NewVersionMissing.name(), &cause);
                Refusal::NewVersionMissing
            })?;
        let until = (self.clock)() + LONGEST_WRITING_AND_TRIAL;
        let terminals = self.terminals_in_the_state();
        let state = StateToWrite::begin_in(&self.handing_on.folder, terminals)
            .map_err(|cause| self.state_is_not_written(&cause))?;
        Ok(Handover {
            asker,
            until,
            state,
            tried,
            step: Step::WritesTheScreens,
        })
    }

    fn terminals_in_the_state(&self) -> Vec<TerminalInTheState> {
        self.terminals
            .in_place
            .iter()
            .map(|(terminal, engine)| TerminalInTheState {
                number: terminal.0,
                process: self
                    .programs
                    .process_of(programs::TerminalNumber(terminal.0))
                    .unwrap_or_default(),
                folder: self
                    .tabs
                    .folder_of(*terminal)
                    .unwrap_or_default()
                    .to_owned(),
                columns: engine.room.columns,
                rows: engine.room.rows,
                bytes_of_the_screen: 0,
            })
            .collect()
    }

    fn hold_the_connections(&mut self, asker: ConnectionNumber) {
        for (number, connection) in &mut self.connections {
            connection.hearing = if *number == asker {
                Hearing::AskedForAHandover
            } else {
                Hearing::HeldForAHandover
            };
        }
    }

    fn refuse_the_handover(&mut self, asker: ConnectionNumber, refusal: Refusal) {
        self.log_a_step(HandoverStep::Refused(refusal.name()));
        self.close(asker, refusal.reason());
    }

    pub(super) fn go_on_with_the_handover(&mut self, ready: &Ready) {
        let Some(handover) = self.handing_on.under_way.take() else {
            return;
        };
        let asker = handover.asker;
        self.hold_the_connections(asker);
        self.hear_the_asker(asker, ready);
        self.awake.children_changed();
        match self.next_step_of(handover) {
            Ok(handover) => self.handing_on.under_way = Some(handover),
            Err(broken) => self.go_on_as_before(asker, broken),
        }
    }

    fn hear_the_asker(&mut self, asker: ConnectionNumber, ready: &Ready) {
        let Some(connection) = self.connections.get_mut(&asker) else {
            return;
        };
        if ready.reads(&connection.line) {
            connection.line.receive();
        }
        if !connection.line.hand_out_what_came().is_empty() {
            self.close(asker, Reason::MessageMalformed);
        } else if connection.line.is_over() {
            self.connection_ended(asker);
        }
    }

    fn next_step_of(&mut self, handover: Handover) -> Result<Handover, Broken> {
        match handover.step {
            Step::WritesTheScreens => self.write_the_next_part(handover).map_err(Broken::from),
            Step::Tries(_) => self.look_at_the_trial(handover).map_err(Broken::from),
            Step::Settles if self.has_settled() || self.now >= handover.until => {
                Err(self.give_up_the_place(&handover))
            }
            Step::Settles => Ok(handover),
        }
    }

    fn write_the_next_part(&mut self, mut handover: Handover) -> Result<Handover, Refusal> {
        if (self.clock)() >= handover.until {
            return Err(Refusal::TimedOut);
        }
        if let Some(terminal) = handover.state.terminal_of_the_next_screen() {
            let screen = self.written_screen_of(TerminalNumber(terminal))?;
            handover
                .state
                .add_a_screen(&screen)
                .map_err(|cause| self.state_is_not_written(&cause))?;
            return Ok(handover);
        }
        self.write_what_all_terminals_share(&handover.state)?;
        self.log_a_step(HandoverStep::StateWritten);
        let trial = Trial::begin(self.handing_on.places.next(), handover.state.file()).map_err(
            |cause| {
                self.log_a_fault(Refusal::NewVersionMissing.name(), &cause);
                Refusal::NewVersionMissing
            },
        )?;
        Ok(Handover {
            step: Step::Tries(trial),
            ..handover
        })
    }

    fn written_screen_of(&mut self, terminal: TerminalNumber) -> Result<Vec<u8>, Refusal> {
        let Some(engine) = self.terminals.in_place_mut(terminal) else {
            return Ok(Vec::new());
        };
        match engine.written_state() {
            Ok(screen) => Ok(screen),
            Err(NotRead::NoMemory | NotRead::HistoryChanged(_)) => {
                self.the_reading_got_no_memory();
                Err(Refusal::NoMemory)
            }
            Err(NotRead::Failed) => {
                self.engine_failed(terminal);
                Err(Refusal::StateNotWritten)
            }
            Err(NotRead::NotWritten(cause)) => {
                self.message_was_not_written(&cause);
                Err(Refusal::StateNotWritten)
            }
        }
    }

    fn write_what_all_terminals_share(&mut self, state: &StateToWrite) -> Result<(), Refusal> {
        let written = self
            .what_all_terminals_share()
            .to_bytes()
            .map_err(|cause| io::Error::other(cause.to_string()))
            .and_then(|shared| state.end_with(&shared));
        written.map_err(|cause| self.state_is_not_written(&cause))
    }

    fn look_at_the_trial(&mut self, mut handover: Handover) -> Result<Handover, Refusal> {
        let outcome = match &mut handover.step {
            Step::Tries(trial) => trial.outcome(),
            Step::WritesTheScreens | Step::Settles => None,
        };
        match outcome {
            None if self.now >= handover.until => Err(Refusal::TimedOut),
            None => Ok(handover),
            Some(Err(refusal)) => Err(refusal),
            Some(Ok(())) => {
                self.log_a_step(HandoverStep::TrialSucceeded);
                self.take_what_the_viewers_sent();
                Ok(Handover {
                    until: self.now + LONGEST_SETTLING,
                    step: Step::Settles,
                    ..handover
                })
            }
        }
    }

    fn has_settled(&self) -> bool {
        self.saves.holds_no_answer()
            && !self.keeping.waits_for_the_disk()
            && self.processes.descriptor().is_none()
            && !self.an_act_waits()
            && !self
                .connections
                .values()
                .any(Connection::waits_for_an_answer)
    }

    fn go_on_as_before(&mut self, asker: ConnectionNumber, broken: Broken) {
        for connection in self.connections.values_mut() {
            connection.is_heard_again(self.now);
        }
        match broken {
            Broken::Refused(refusal) => self.refuse_the_handover(asker, refusal),
            Broken::NewVersionNotStarted(cause) => {
                self.log_a_fault("new-version-not-started", &cause);
                self.log_a_step(HandoverStep::NewVersionNotStarted);
                self.close(asker, Reason::NewVersionMissing);
            }
        }
        self.children_changed();
    }

    pub(super) fn break_the_handover_off(&mut self) {
        if self.handing_on.under_way.take().is_some() {
            self.children_changed();
        }
    }
}
