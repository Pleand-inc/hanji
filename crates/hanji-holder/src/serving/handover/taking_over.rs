use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::first::HolderNumber;
use hanji_protocol::numbers::TerminalNumber;
use hanji_system::{Listener, StandardInput, Waiting};
use rustix::stdio::dup2_stdin;

use super::HandingOn;
use super::descriptors::taken_from;
use super::form::StateToRead;
use super::giving_up::NOTHING_TO_READ;
use super::shared::{Shared, WrittenEngine};
use super::trial::{Answer, engine_in};
use crate::log::{Entry, HandoverStep, LogFile};
use crate::moments::Moments;
use crate::programs::{self, Programs};
use crate::records::{Disk, Keeping, Shelf};
use crate::serving::acts_on_trust::Acts;
use crate::serving::awake::{Awake, Want};
use crate::serving::beginning::signals;
use crate::serving::channels::Channels;
use crate::serving::doors::{Door, socket_for_acts_in, socket_for_viewers_in};
use crate::serving::engine::Engine;
use crate::serving::failure::Failure;
use crate::serving::holder::Holder;
use crate::serving::kept_engine::KeptEngine;
use crate::serving::output::Rooms;
use crate::serving::processes::Processes;
use crate::serving::saving::Saves;
use crate::serving::settings::Settings;
use crate::serving::terminals::Terminals;
use crate::tabs::Tabs;

const LONGEST_READING_OF_THE_SCREENS: Duration = Duration::from_secs(10);

type ReadEngines<E> = BTreeMap<u64, Result<Option<E>, Answer>>;

#[derive(Debug)]
struct Inherited {
    state: StateToRead,
    shared: Shared,
    listener_for_viewers: OwnedFd,
    listener_for_acts: OwnedFd,
    lock: OwnedFd,
    input_of_its_life: Option<OwnedFd>,
    ends_of_the_programs: Vec<OwnedFd>,
}

#[derive(Debug)]
struct Engines<E> {
    in_place: BTreeMap<TerminalNumber, KeptEngine<E>>,
    lost: Vec<TerminalNumber>,
}

fn what_lies_at_the_standard_input() -> io::Result<Vec<OwnedFd>> {
    let laid_ready = UnixStream::from(io::stdin().as_fd().try_clone_to_owned()?);
    dup2_stdin(File::open(NOTHING_TO_READ)?)?;
    taken_from(&laid_ready)
}

impl Inherited {
    fn from_the_standard_input() -> Result<Self, Failure> {
        let descriptors = what_lies_at_the_standard_input().map_err(Failure::NothingHandedOn)?;
        let mut descriptors = descriptors.into_iter();
        let mut next = || {
            descriptors
                .next()
                .ok_or_else(|| Failure::NothingHandedOn(ErrorKind::UnexpectedEof.into()))
        };
        let state = StateToRead::of(next()?.into())
            .map_err(|unread| Failure::StateNotRead(unread.to_string()))?;
        let shared = Shared::of_the_form(state.form, &state.shared)
            .map_err(|cause| Failure::StateNotRead(cause.to_string()))?;
        Ok(Self {
            listener_for_viewers: next()?,
            listener_for_acts: next()?,
            lock: next()?,
            input_of_its_life: shared.ends_with_its_input.then(next).transpose()?,
            ends_of_the_programs: descriptors.collect(),
            state,
            shared,
        })
    }
}

fn read_in_time<E: Engine>(state: StateToRead) -> ReadEngines<E> {
    let begun = Instant::now();
    let (tells, told) = channel();
    let expected = state.screens.len();
    let reader = thread::Builder::new()
        .name("screens".to_owned())
        .spawn(move || {
            for place in &state.screens {
                if tells
                    .send((place.terminal, engine_in::<E>(&state, place)))
                    .is_err()
                {
                    return;
                }
            }
        });
    let mut read = BTreeMap::new();
    while reader.is_ok() && read.len() < expected {
        let left = LONGEST_READING_OF_THE_SCREENS.saturating_sub(begun.elapsed());
        match told.recv_timeout(left) {
            Ok((terminal, engine)) => read.insert(terminal, engine),
            Err(_) => break,
        };
    }
    read
}

impl<E: Engine> Engines<E> {
    fn of(written: Vec<WrittenEngine>, mut read: ReadEngines<E>, moments: Moments) -> Self {
        let mut engines = Self {
            in_place: BTreeMap::new(),
            lost: Vec::new(),
        };
        for written in written {
            let terminal = written.terminal;
            let engine = if let Some(Ok(engine)) = read.remove(&terminal.0) {
                engine
            } else {
                engines.lost.push(terminal);
                None
            };
            engines
                .in_place
                .insert(terminal, written.read(engine, moments));
        }
        engines
    }
}

impl<E: Engine> Holder<E> {
    pub fn take_over<D: Disk + Send + 'static>(
        settings: Settings,
        mut disk: D,
    ) -> Result<Self, Failure> {
        let inherited = Inherited::from_the_standard_input().inspect_err(|failure| {
            if let Some(event) = failure.event() {
                LogFile::at(&settings.log).write(&mut disk, Entry::of_now(event));
            }
        })?;
        Self::take_over_with(settings, (inherited, disk))
    }

    fn take_over_with<D: Disk + Send + 'static>(
        settings: Settings,
        (inherited, disk): (Inherited, D),
    ) -> Result<Self, Failure> {
        let Inherited { state, shared, .. } = inherited;
        let now = (settings.clock)();
        let moments = Moments::of_a_state(shared.written_at, now);
        let mut shelf = Shelf::in_folder(&settings.folder, disk);
        drop(shelf.read_records());
        let keeping = Keeping::start(shelf, &settings.log, shared.opening)
            .map_err(Failure::NoThreadForTheDisk)?;
        let mut log = keeping.log();
        log.take_the_panics_of_the_program();
        let (signals, at_the_end_of_a_program) = signals().map_err(Failure::NoSignals)?;
        let programs = Programs::handed_on(
            programs::Settings {
                helper: settings.helper,
                socket: socket_for_viewers_in(&settings.folder),
                environment: settings.environment,
                open_files: shared.programs.open_files(),
                most_terminals: settings.limits.terminals,
                at_the_end_of_a_program,
            },
            (shared.programs, inherited.ends_of_the_programs),
            moments,
        )
        .map_err(Failure::NothingHandedOn)
        .inspect_err(|failure| {
            if let Some(event) = failure.event() {
                log.write(event);
            }
        })?;
        let engines = Engines::of(shared.engines, read_in_time(state), moments);
        let mut terminals =
            Terminals::whose_engines_are_numbered_after(shared.number_of_the_last_engine);
        terminals.in_place = engines.in_place;
        terminals.colors = shared.colors.into();
        let door =
            |listener, path| Door::of(Listener::handed_on(listener, path, settings.user.clone()));
        let mut holder = Self {
            now,
            clock: settings.clock,
            number: HolderNumber(shared.number_of_the_holder),
            spoken: settings.spoken,
            home: settings.home,
            limits: settings.limits,
            lock: inherited.lock.into(),
            door_for_viewers: door(
                inherited.listener_for_viewers,
                socket_for_viewers_in(&settings.folder),
            ),
            door_for_acts: door(
                inherited.listener_for_acts,
                socket_for_acts_in(&settings.folder),
            ),
            waiting: Waiting::new().map_err(Failure::NoWait)?,
            signals,
            input_of_its_life: inherited.input_of_its_life.map(StandardInput::from),
            programs,
            rooms: Rooms::default(),
            processes: Processes::handed_on(shared.processes, settings.ps),
            tabs: Tabs::handed_on(shared.tabs, moments)
                .beside_the_quick_shell(shared.quick_shell, moments),
            terminals,
            sizes_tried: BTreeMap::new(),
            sizes_that_stay: BTreeSet::new(),
            handing_on: HandingOn::from_the_folder(&settings.folder, settings.words),
            keeping,
            saves: Saves::default(),
            log,
            awake: Awake::kept_by(settings.caffeinate),
            connections: BTreeMap::new(),
            connections_made: shared.connections_made,
            moments: shared.moments,
            leaving: Vec::new(),
            acts: Acts::default(),
            channels: Channels::default(),
            ends_by: None,
        };
        holder.takes_up_the_reach(shared.reach, (&settings.folder, &settings.log));
        holder.goes_on_with(&engines.lost, shared.is_open_to_other_devices);
        Ok(holder)
    }

    fn goes_on_with(&mut self, lost: &[TerminalNumber], is_open_to_other_devices: bool) {
        self.now = (self.clock)();
        self.log_a_step(HandoverStep::TookOver);
        self.sizes_that_stay = self.terminals.in_place.keys().copied().collect();
        self.keeps_awake(Want::ItIsOpenToOtherDevices, is_open_to_other_devices);
        self.saves.something_changed();
        self.keep_the_quick_shell_out_of_the_records();
        for terminal in lost {
            self.log_a_step(HandoverStep::ScreenLost);
            if let Some(room) = self.terminals.begin_anew_after_a_lost_screen(*terminal) {
                self.program_gets_the_room(*terminal, room);
            }
            self.records_changed(*terminal);
        }
        self.children_changed();
    }
}
