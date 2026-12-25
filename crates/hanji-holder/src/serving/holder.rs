use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use hanji_engine::terminal::Terminal;
use hanji_protocol::first::HolderNumber;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::versions::Versions;

use super::acts_on_trust::Acts;
use super::awake::{Awake, Want};
use super::channels::Channels;
use super::connection::Connection;
use super::doors::Door;
use super::engine::Engine;
use super::failure::Failure;
use super::handover::HandingOn;
use super::leaving::LeavingLine;
use super::limits::Limits;
use super::output::Rooms;
use super::processes::Processes;
use super::saving::Saves;
use super::showing::TriedSize;
use super::terminals::Terminals;
use super::waiting::{Interests, Ready, Waiting};
use crate::log::{Event, Log};
use crate::programs::Programs;
use crate::records::Keeping;
use crate::tabs::{ConnectionNumber, Tabs};

const BYTES_OF_A_SIGNAL_READ_AT_ONCE: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Going {
    On,
    ToItsEnd,
}

#[derive(Debug)]
pub struct Signals {
    pub to_end: UnixStream,
    pub of_a_child: UnixStream,
}

#[derive(Debug)]
pub struct Holder<E = Terminal> {
    pub(super) now: Instant,
    pub(super) clock: fn() -> Instant,
    pub(super) number: HolderNumber,
    pub(super) spoken: Versions,
    pub(super) home: PathBuf,
    pub(super) limits: Limits,
    pub(super) lock: File,
    pub(super) door_for_viewers: Door,
    pub(super) door_for_acts: Door,
    pub(super) waiting: Waiting,
    pub(super) signals: Signals,
    pub(super) input_of_its_life: Option<File>,
    pub(super) programs: Programs,
    pub(super) rooms: Rooms,
    pub(super) processes: Processes,
    pub(super) tabs: Tabs,
    pub(super) terminals: Terminals<E>,
    pub(super) sizes_tried: BTreeMap<TerminalNumber, TriedSize>,
    pub(super) handing_on: HandingOn,
    pub(super) keeping: Keeping,
    pub(super) saves: Saves,
    pub(super) log: Log,
    pub(super) awake: Awake,
    pub(super) connections: BTreeMap<ConnectionNumber, Connection>,
    pub(super) connections_made: u64,
    pub(super) moments: u64,
    pub(super) leaving: Vec<LeavingLine>,
    pub(super) acts: Acts,
    pub(super) channels: Channels,
    pub(super) ends_by: Option<Instant>,
}

fn drained(stream: &mut UnixStream) {
    let mut bytes = [0; BYTES_OF_A_SIGNAL_READ_AT_ONCE];
    while stream.read(&mut bytes).is_ok_and(|count| count > 0) {}
}

impl<E: Engine> Holder<E> {
    pub(super) fn next_moment(&mut self) -> u64 {
        self.moments += 1;
        self.moments
    }

    pub fn turn(&mut self) -> Result<Going, Failure> {
        let ready = self.wait()?;
        self.now = (self.clock)();
        self.hear_the_signals(&ready);
        if self.ends_by.is_none() {
            if !self.lets_nobody_in() {
                self.let_connections_in(&ready);
            }
            self.hear_the_connections(&ready);
            self.hear_the_acts(&ready);
            self.hear_the_channels(&ready);
        }
        let a_child_changed = ready.reads(&self.signals.of_a_child);
        if a_child_changed {
            drained(&mut self.signals.of_a_child);
        }
        if self.hands_over() {
            self.go_on_with_the_handover(&ready);
        } else {
            self.hear_the_programs(&ready);
            if a_child_changed {
                self.children_changed();
            }
        }
        self.time_passes();
        self.save()?;
        self.send_to_the_connections();
        self.send_to_those_that_leave();
        Ok(if self.has_ended() {
            Going::ToItsEnd
        } else {
            Going::On
        })
    }

    pub fn is_open_to_other_devices(&mut self, is_open: bool) {
        self.keeps_awake(Want::ItIsOpenToOtherDevices, is_open);
    }

    pub(super) fn keeps_awake(&mut self, want: Want, holds: bool) {
        if let Err(cause) = self.awake.is_kept(want, holds) {
            self.log.write(Event::CaffeinateNotStarted {
                error: (&cause).into(),
            });
        }
    }

    fn wait(&self) -> Result<Ready, Failure> {
        self.waiting
            .until_one_is_ready(&self.interests(), self.longest_wait())
            .map_err(Failure::NoWait)
    }

    fn interests(&self) -> Interests {
        let mut interests = Interests::default();
        interests.wait_to_read(&self.signals.to_end);
        interests.wait_to_read(&self.signals.of_a_child);
        interests.wait_to_read(&self.keeping);
        if let Some(asked) = self.processes.descriptor() {
            interests.wait_to_read(&asked);
        }
        if self.hands_over() {
            self.gather_the_handover(&mut interests);
        } else {
            self.gather_the_programs(&mut interests);
        }
        for line in self
            .connections
            .values()
            .map(|connection| &connection.line)
            .chain(self.leaving.iter().map(|leaving| &leaving.line))
            .filter(|line| line.has_unsent())
        {
            interests.wait_to_write(line);
        }
        if self.ends_by.is_none() {
            self.gather_what_the_end_leaves_out(&mut interests);
        }
        interests
    }

    fn gather_what_the_end_leaves_out(&self, interests: &mut Interests) {
        if let Some(input) = &self.input_of_its_life {
            interests.wait_to_read(input);
        }
        for door in [&self.door_for_viewers, &self.door_for_acts] {
            if door.rests_until().is_none() && !self.lets_nobody_in() {
                interests.wait_to_read(door);
            }
        }
        for connection in self
            .connections
            .values()
            .filter(|connection| connection.is_heard())
        {
            interests.wait_to_read(&connection.line);
        }
        self.acts.gather(interests);
        self.channels.gather(interests);
    }

    fn longest_wait(&self) -> Option<Duration> {
        if self
            .connections
            .values()
            .any(|connection| connection.has_unread_messages && connection.is_heard())
        {
            return Some(Duration::ZERO);
        }
        let now = (self.clock)();
        self.wakes_at()
            .map(|moment| moment.saturating_duration_since(now))
            .into_iter()
            .chain(self.wait_of_the_reach())
            .min()
    }

    fn wakes_for_the_programs_at(&self) -> Option<Instant> {
        [
            self.programs.wakes_at(),
            self.next_look_for_room(),
            self.terminals.wakes_at(),
            self.sizes_are_tried_again_at(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn wakes_at(&self) -> Option<Instant> {
        [
            if self.hands_over() {
                self.wakes_for_the_handover_at()
            } else {
                self.wakes_for_the_programs_at()
            },
            self.processes.wakes_at(),
            self.tabs.wakes_at(),
            self.keeping.wakes_at(),
            self.door_for_viewers.rests_until(),
            self.door_for_acts.rests_until(),
            self.ends_by,
        ]
        .into_iter()
        .flatten()
        .chain(self.connections.values().filter_map(Connection::wakes_at))
        .chain(self.leaving.iter().map(|leaving| leaving.until))
        .min()
    }

    fn hear_the_signals(&mut self, ready: &Ready) {
        let is_told_to_end = ready.reads(&self.signals.to_end) || self.its_input_ended(ready);
        if is_told_to_end {
            drained(&mut self.signals.to_end);
            self.begin_its_end();
        }
    }

    fn its_input_ended(&mut self, ready: &Ready) -> bool {
        let mut bytes = [0; BYTES_OF_A_SIGNAL_READ_AT_ONCE];
        self.input_of_its_life
            .as_mut()
            .filter(|input| ready.reads(input))
            .is_some_and(|input| input.read(&mut bytes).is_ok_and(|count| count == 0))
    }

    fn time_passes_for_the_programs(&mut self) {
        for happened in self.programs.time_passed(self.now) {
            self.take_what_happened(&happened);
        }
        for terminal in self.terminals.time_passed(self.now) {
            self.engine_failed(terminal);
        }
        self.try_the_sizes_again();
    }

    fn time_passes(&mut self) {
        if !self.hands_over() {
            self.time_passes_for_the_programs();
        }
        let reaction = self.tabs.time_passed(self.now);
        self.react(reaction);
        self.processes.turn(self.now);
        if self.processes.forget_the_outlived_that_ended(self.now) {
            self.saves.something_changed();
        }
        self.close_those_whose_time_is_over();
    }
}
