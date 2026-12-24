use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use hanji_protocol::numbers::TerminalNumber;

use super::engine::Engine;
use super::holder::Holder;
use super::kept_engine::Told;
use super::pending::MadeBy;
use super::waiting::{Interests, Ready};
use crate::log::{self, Event};
use crate::programs::{self, End, Happened, RunNumber};

const SHORTEST_TIME_TO_THE_NEXT_LOOK: Duration = Duration::from_millis(5);
const LONGEST_TIME_TO_THE_NEXT_LOOK: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub struct Rooms {
    told_in_vain: BTreeSet<RunNumber>,
    looked_at: Option<Instant>,
    until_the_next_look: Duration,
}

impl Default for Rooms {
    fn default() -> Self {
        Self {
            told_in_vain: BTreeSet::new(),
            looked_at: None,
            until_the_next_look: SHORTEST_TIME_TO_THE_NEXT_LOOK,
        }
    }
}

fn number_of(terminal: programs::TerminalNumber) -> TerminalNumber {
    TerminalNumber(terminal.0)
}

fn end_in_the_log(end: End) -> log::End {
    match end {
        End::Status(status) => log::End::Status(status),
        End::Signal(signal) => log::End::Signal(signal),
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn gather_the_programs(&self, interests: &mut Interests) {
        for wait in self.programs.waits() {
            let Some(primary) = self.programs.primary(wait.run) else {
                continue;
            };
            if wait.for_output {
                interests.wait_to_read(&primary);
            }
            if wait.for_room && !self.rooms.told_in_vain.contains(&wait.run) {
                interests.wait_to_write(&primary);
            }
        }
    }

    pub(super) fn next_look_for_room(&self) -> Option<Instant> {
        self.programs
            .waits()
            .iter()
            .any(|wait| wait.for_room)
            .then(|| {
                self.rooms
                    .looked_at
                    .map_or(self.now, |looked| looked + self.rooms.until_the_next_look)
            })
    }

    pub(super) fn hear_the_programs(&mut self, ready: &Ready) {
        for wait in self.programs.waits() {
            let has_printed = self
                .programs
                .primary(wait.run)
                .is_some_and(|primary| ready.reads(&primary));
            if wait.for_output && has_printed {
                for happened in self.programs.output_is_ready(wait.run, self.now) {
                    self.take_what_happened(&happened);
                }
            }
        }
        self.give_the_input_that_waits(ready);
    }

    fn give_the_input_that_waits(&mut self, ready: &Ready) {
        let is_a_look = self
            .next_look_for_room()
            .is_some_and(|look| self.now >= look);
        let mut took_something = false;
        for wait in self.programs.waits() {
            let is_told = self
                .programs
                .primary(wait.run)
                .is_some_and(|primary| ready.writes(&primary));
            if !wait.for_room || !(is_told || is_a_look) {
                continue;
            }
            if self.programs.room_is_ready(wait.run) {
                took_something = true;
                self.rooms.told_in_vain.remove(&wait.run);
            } else {
                self.rooms.told_in_vain.insert(wait.run);
            }
        }
        if took_something {
            self.rooms.until_the_next_look = SHORTEST_TIME_TO_THE_NEXT_LOOK;
        }
        if is_a_look {
            self.rooms.looked_at = Some(self.now);
            if !took_something {
                self.rooms.until_the_next_look =
                    (self.rooms.until_the_next_look * 2).min(LONGEST_TIME_TO_THE_NEXT_LOOK);
            }
        }
    }

    pub(super) fn children_changed(&mut self) {
        self.awake.children_changed();
        for happened in self.programs.children_changed(self.now) {
            self.take_what_happened(&happened);
        }
        for ended in self.programs.take_the_ended_processes() {
            if self.processes.ended(ended.process) {
                self.saves.something_changed();
                self.log.write(Event::ProgramEnded {
                    process: ended.process.cast_unsigned(),
                    end: end_in_the_log(ended.end),
                });
            }
        }
    }

    pub fn take_what_happened(&mut self, happened: &Happened) {
        match happened {
            Happened::Printed { terminal, bytes } => {
                self.take_output(number_of(*terminal), bytes);
                return;
            }
            Happened::Runs { terminal, process } => {
                self.processes.became_a_program(*process);
                self.log.write(Event::ProgramStarted {
                    process: process.cast_unsigned(),
                });
                self.terminals.start_succeeded(number_of(*terminal));
                self.sizes_tried.remove(&number_of(*terminal));
                self.handing_on
                    .sizes_that_stay
                    .remove(&number_of(*terminal));
            }
            Happened::NotStarted { terminal, reason } => {
                self.log.write(Event::RequestFailed {
                    result: reason.name(),
                    error: None,
                });
                self.terminals.start_failed(number_of(*terminal));
            }
            Happened::Ended { terminal, .. } => self.its_program_ended(number_of(*terminal)),
        }
        let reaction = self.tabs.happened(happened, self.now);
        self.react(reaction);
        if let Happened::Runs { terminal, .. } = happened {
            self.records_changed(number_of(*terminal));
            self.decide_the_size_of(number_of(*terminal));
        }
    }

    fn take_output(&mut self, terminal: TerminalNumber, bytes: &[u8]) {
        self.terminals.make_a_missing_engine(terminal);
        let now = self.now;
        let told = self
            .terminals
            .that_takes_the_output_of(terminal)
            .map(|engine| engine.take(bytes, now));
        match told {
            Some(Ok(told)) => self.hear_the_engine_of(terminal, &told),
            Some(Err(_)) => self.engine_failed(terminal),
            None => {}
        }
    }

    fn its_program_ended(&mut self, terminal: TerminalNumber) {
        let now = self.now;
        let told = self
            .terminals
            .in_place_mut(terminal)
            .filter(|engine| engine.is_there())
            .map(|engine| engine.its_program_ended(now));
        match told {
            Some(Ok(told)) => self.hear_the_engine_of(terminal, &told),
            Some(Err(_)) => self.engine_failed(terminal),
            None => {}
        }
        self.records_changed(terminal);
    }

    fn hear_the_engine_of(&mut self, terminal: TerminalNumber, told: &Told) {
        if !told.replies.is_empty()
            && let Err(programs::InputRefusal::Full) = self
                .programs
                .reply(programs::TerminalNumber(terminal.0), &told.replies)
        {
            self.log.write(Event::LimitReached {
                limit: "input-full",
            });
        }
        if told.changed.title {
            self.title_changed(terminal);
        }
        if self.terminals.is_starting(terminal) {
            return;
        }
        if told.changed.records {
            self.records_changed(terminal);
        }
        if told.changed.title || told.changed.records {
            self.terminal_changed(terminal, MadeBy::ItsProgram);
        }
        for connection in self
            .connections
            .values_mut()
            .filter(|connection| connection.is_attached())
        {
            if told.rang {
                connection.pending.bell(terminal);
            }
            if told.asked_to_copy && connection.shows(terminal) {
                connection.pending.copied_text(terminal);
            }
        }
    }

    fn title_changed(&mut self, terminal: TerminalNumber) {
        let title = self
            .terminals
            .that_takes_the_output_of(terminal)
            .map_or_default(|engine| engine.title().to_owned());
        let reaction = self.tabs.title_is(terminal, &title);
        self.react_to_what(reaction, MadeBy::ItsProgram);
    }

    pub(super) fn records_changed(&mut self, terminal: TerminalNumber) {
        let records = self
            .terminals
            .in_place(terminal)
            .map_or_default(|engine| engine.records().to_vec());
        let reaction = self.tabs.records_are((terminal, &records), self.now);
        self.react_to_what(reaction, MadeBy::ItsProgram);
    }

    pub(super) fn engine_failed(&mut self, terminal: TerminalNumber) {
        self.log.write(Event::EngineFailed {
            terminal: terminal.0,
        });
        let is_starting = self.terminals.is_starting(terminal);
        if let Some(room) = self
            .terminals
            .replace_the_engine_that_failed(terminal, self.now)
        {
            self.program_gets_the_room(terminal, room);
        }
        if !is_starting {
            self.records_changed(terminal);
            self.terminal_changed(terminal, MadeBy::ItsProgram);
        }
    }
}
