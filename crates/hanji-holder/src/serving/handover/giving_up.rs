use std::ffi::{CString, OsStr};
use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::closing::Reason;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::{FromViewer, InputSource};
use nix::unistd::execv;
use rustix::stdio::dup2_stdin;

use super::descriptors::laid_ready;
use super::form::StateToWrite;
use super::places::PlaceBefore;
use super::{Broken, Handover};
use crate::log::HandoverStep;
use crate::serving::awake::Want;
use crate::serving::connection::Stand;
use crate::serving::engine::Engine;
use crate::serving::holder::Holder;
use crate::serving::limits::{MOST_UNANSWERED_REQUESTS, MOST_WAITING_REFUSALS};
use crate::serving::shown::room_of_a_program;
use crate::tabs::ConnectionNumber;

pub const TAKE_OVER: &str = "--take-over";
pub const NOTHING_TO_READ: &str = "/dev/null";

const LONGEST_FAREWELL_OF_ALL: Duration = Duration::from_secs(1);
const LONGEST_WAIT_FOR_THE_DISK: Duration = Duration::from_millis(500);
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(5);

fn as_a_word(text: &OsStr) -> io::Result<CString> {
    CString::new(text.as_bytes()).map_err(io::Error::other)
}

impl<E: Engine> Holder<E> {
    pub(super) fn take_what_the_viewers_sent(&mut self) {
        for number in self.connections.keys().copied().collect::<Vec<_>>() {
            self.take_what_was_sent_by(number);
        }
    }

    fn take_what_was_sent_by(&mut self, number: ConnectionNumber) {
        let Some(connection) = self.connections.get_mut(&number) else {
            return;
        };
        let purpose = match connection.stand {
            Stand::BeforeItsFirstMessage { .. } => return,
            Stand::Reporting { .. } => Purpose::Report,
            Stand::Attached { .. } => Purpose::Attach,
        };
        connection.line.receive();
        let came = connection.line.hand_out_what_came();
        let mut rest = came.as_slice();
        while let Ok(Some((message, after_it))) = message_at_the_start(rest) {
            let Ok(message) = FromViewer::read(message, purpose) else {
                break;
            };
            if !self.can_still_take(&message, number) {
                break;
            }
            if let Some(connection) = self.connections.get_mut(&number) {
                connection.handled_messages += 1;
                connection.unanswered_requests += usize::from(message.request().is_some());
            }
            self.take_a_message(message, number);
            rest = after_it;
        }
        if let Some(connection) = self.connections.get_mut(&number) {
            connection.line.keep_for_later(rest.to_vec());
        }
    }

    fn can_still_take(&self, message: &FromViewer, by: ConnectionNumber) -> bool {
        let has_room_for_an_answer = self.connections.get(&by).is_some_and(|connection| {
            connection.pending.count_of_refusals() < MOST_WAITING_REFUSALS
                && connection.unanswered_requests < MOST_UNANSWERED_REQUESTS
        });
        has_room_for_an_answer
            && match message {
                FromViewer::Input(input) => {
                    input.source != InputSource::Typed
                        || self.typing_leaves_the_size(input.terminal, by)
                }
                FromViewer::Taken(_)
                | FromViewer::Looking(_)
                | FromViewer::Session(_)
                | FromViewer::Tell(_) => true,
                FromViewer::ChangeTabs(_)
                | FromViewer::Start(_)
                | FromViewer::Show(_)
                | FromViewer::Size(_)
                | FromViewer::ReadHistory(_)
                | FromViewer::Colours(_)
                | FromViewer::OpenQuickTerminal(_)
                | FromViewer::SendText(_)
                | FromViewer::StartReport(_) => false,
            }
    }

    fn typing_leaves_the_size(&self, terminal: TerminalNumber, by: ConnectionNumber) -> bool {
        let shown = self.connections.get(&by).and_then(|connection| {
            connection
                .shown
                .iter()
                .find(|shown| shown.terminal == terminal)
        });
        let engine = self.terminals.in_place(terminal);
        shown
            .zip(engine)
            .is_none_or(|(shown, engine)| room_of_a_program(shown.room) == engine.room)
    }

    pub(super) fn give_up_the_place(&mut self, handover: &Handover) -> Broken {
        if let Err(refusal) = self.write_what_all_terminals_share(&handover.state) {
            return Broken::Refused(refusal);
        }
        let before = match self.handing_on.places.put_the_next_in_place(handover.tried) {
            Ok(before) => before,
            Err(cause) => return Broken::NewVersionNotStarted(cause),
        };
        let cause = self.go_on_as_the_new_version(&handover.state);
        self.take_the_place_back(before);
        Broken::NewVersionNotStarted(cause)
    }

    fn go_on_as_the_new_version(&mut self, state: &StateToWrite) -> io::Error {
        let was_open = self.awake.is_wanted_for(Want::ItIsOpenToOtherDevices);
        let cause = match self.descriptors_laid_ready(state) {
            Ok(laid_ready) => {
                self.say_farewell();
                self.log_a_step(HandoverStep::PlaceGivenUp);
                if let Err(cause) = self
                    .keeping
                    .does_all_that_was_given(LONGEST_WAIT_FOR_THE_DISK)
                {
                    self.log_a_fault("log-not-written", &io::Error::other(cause.to_string()));
                }
                self.exec_with(&laid_ready)
            }
            Err(cause) => cause,
        };
        self.keeps_awake(Want::ItIsOpenToOtherDevices, was_open);
        cause
    }

    fn descriptors_laid_ready(&self, state: &StateToWrite) -> io::Result<UnixStream> {
        let mut descriptors = vec![
            state.file().as_fd(),
            self.door_for_viewers.listener.as_fd(),
            self.door_for_acts.listener.as_fd(),
            self.lock.as_fd(),
        ];
        descriptors.extend(self.input_of_its_life.as_ref().map(AsFd::as_fd));
        descriptors.extend(self.programs.descriptors());
        laid_ready(&descriptors)
    }

    fn say_farewell(&mut self) {
        self.sizes_that_stay = self.terminals.in_place.keys().copied().collect();
        for connection in self.connections.values_mut() {
            connection.shown.clear();
        }
        for number in self.connections.keys().copied().collect::<Vec<_>>() {
            self.close(number, Reason::HandedOver);
        }
        self.say_farewell_to_the_other_devices();
        self.awake.let_everything_go();
        let began = Instant::now();
        while began.elapsed() < LONGEST_FAREWELL_OF_ALL
            && !(self.leaving.is_empty() && self.awake.has_no_child())
        {
            thread::sleep(BETWEEN_TWO_LOOKS);
            self.now = (self.clock)();
            self.send_to_those_that_leave();
            self.awake.children_changed();
        }
    }

    fn exec_with(&mut self, laid_ready: &impl AsFd) -> io::Error {
        let program = self.handing_on.places.present().as_os_str();
        let words = [program, OsStr::new(TAKE_OVER)]
            .into_iter()
            .chain(self.handing_on.words.iter().map(AsRef::as_ref))
            .map(as_a_word)
            .collect::<io::Result<Vec<_>>>();
        let started = as_a_word(program).and_then(|program| {
            let words = words?;
            dup2_stdin(laid_ready)?;
            execv(&program, &words).map_err(io::Error::from)
        });
        let Err(cause) = started;
        if let Err(cause) = self.take_the_standard_input_back() {
            self.log_a_fault("standard-input-not-restored", &cause);
        }
        cause
    }

    fn take_the_standard_input_back(&self) -> io::Result<()> {
        match &self.input_of_its_life {
            Some(input) => dup2_stdin(input),
            None => dup2_stdin(File::open(NOTHING_TO_READ)?),
        }
        .map_err(io::Error::from)
    }

    fn take_the_place_back(&mut self, before: PlaceBefore) {
        if let Err(cause) = self.handing_on.places.give_the_place_back(before) {
            self.log_a_fault("place-not-taken-back", &cause);
        }
    }
}
