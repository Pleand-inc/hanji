use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::path::Path;
use std::process;

use hanji_protocol::first::{BYTES_OF_THE_NUMBER_OF_A_HOLDER, HolderNumber};
use hanji_system::files::keep_folder_for;
use hanji_system::{Lock, StandardInput, User, Waiting, Waker, Wakes};

#[cfg(unix)]
use super::acts_on_trust::Acts;
#[cfg(unix)]
use super::awake::Awake;
#[cfg(unix)]
use super::channels::Channels;
#[cfg(unix)]
use super::doors::socket_for_acts_in;
use super::doors::{Door, lock_in, no_path_is_too_long_in, socket_for_viewers_in};
use super::engine::Engine;
use super::failure::Failure;
#[cfg(unix)]
use super::handover::HandingOn;
use super::holder::{Holder, Signals};
use super::output::Rooms;
use super::processes::{Processes, end_those_that_outlived_their_holder};
use super::saving::Saves;
use super::settings::Settings;
use super::terminals::Terminals;
use crate::log::{Entry, Event, LogFile};
use crate::programs::{self, MOST_OPEN_FILES, OpenFiles, Programs};
use crate::records::{Disk, Keeping, Opening, Shelf};
use crate::tabs::Tabs;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug)]
struct Ears {
    number: HolderNumber,
    number_before_the_first_engine: u64,
    waiting: Waiting,
    signals: Signals,
    at_the_end_of_a_program: Waker,
    input_of_its_life: Option<StandardInput>,
    door_for_viewers: Door,
    #[cfg(unix)]
    door_for_acts: Door,
}

pub fn signals() -> Result<(Signals, Waker), hanji_system::Failure> {
    let to_end = Wakes::when_this_program_is_told_to_end()?;
    let (of_a_child, at_the_end_of_a_program) = Wakes::when_a_child_changes()?;
    Ok((Signals { to_end, of_a_child }, at_the_end_of_a_program))
}

fn number_of_a_holder() -> Result<HolderNumber, getrandom::Error> {
    let mut number = [0; BYTES_OF_THE_NUMBER_OF_A_HOLDER];
    getrandom::fill(&mut number)?;
    Ok(HolderNumber(number))
}

fn only_holder_in(folder: &Path) -> Result<Lock, Failure> {
    no_path_is_too_long_in(folder)?;
    keep_folder_for(&User::of_this_program(), folder).map_err(Failure::Folder)?;
    lock_in(folder)
}

impl Ears {
    fn open(settings: &Settings) -> Result<Self, Failure> {
        let door_at = |path| Door::open(path, settings.user.clone());
        let number = number_of_a_holder().map_err(Failure::NoNumber)?;
        let number_before_the_first_engine = getrandom::u64().map_err(Failure::NoNumber)?;
        let waiting = Waiting::new().map_err(Failure::NoWait)?;
        let (signals, at_the_end_of_a_program) = signals().map_err(Failure::NoSignals)?;
        Ok(Self {
            number,
            number_before_the_first_engine,
            waiting,
            signals,
            at_the_end_of_a_program,
            input_of_its_life: settings
                .ends_with_its_input
                .then(StandardInput::of_this_program)
                .transpose()
                .map_err(Failure::NoInput)?,
            #[cfg(unix)]
            door_for_acts: door_at(socket_for_acts_in(&settings.folder))?,
            door_for_viewers: door_at(socket_for_viewers_in(&settings.folder))?,
        })
    }
}

impl<E: Engine> Holder<E> {
    pub fn begin<D: Disk + Send + 'static>(
        settings: Settings,
        mut disk: D,
    ) -> Result<Self, Failure> {
        let lock = only_holder_in(&settings.folder).inspect_err(|failure| {
            if let Some(event) = failure.event() {
                LogFile::at(&settings.log).write(&mut disk, Entry::of_now(event));
            }
        })?;
        Self::begin_alone(settings, (lock, disk))
    }

    fn begin_alone<D: Disk + Send + 'static>(
        settings: Settings,
        held: (Lock, D),
    ) -> Result<Self, Failure> {
        let (lock, disk) = held;
        let limit_before = OpenFiles::of_this_process();
        let raised = limit_before.raised_to(MOST_OPEN_FILES).set();
        let mut shelf = Shelf::in_folder(&settings.folder, disk);
        let mut found = shelf.read_records();
        let trust = shelf.read_trust().ok().flatten().unwrap_or_default();
        let outlived = mem::take(&mut found.records.programs);
        let tabs = Tabs::after_the_last_holder(found.records.clone());
        let opening = Opening::of_what_was_found(found, trust);
        let keeping =
            Keeping::start(shelf, &settings.log, opening).map_err(Failure::NoThreadForTheDisk)?;
        let mut log = keeping.log();
        log.take_the_panics_of_the_program();
        log.write(Event::HolderStarted {
            version: VERSION,
            process: process::id(),
        });
        if let Err(cause) = raised {
            log.write(Event::RequestFailed {
                result: "open-files-not-raised",
                error: cause.of_the_system().map(Into::into),
            });
        }
        let outlived_a_kill =
            end_those_that_outlived_their_holder(outlived, settings.ps.as_deref());
        let ears = Ears::open(&settings).inspect_err(|failure| {
            if let Some(event) = failure.event() {
                log.write(event);
            }
        })?;
        #[cfg(unix)]
        let acts = Acts::of_this_computer(
            (&settings.folder, &settings.log),
            keeping.as_an_opening().trust,
            &mut log,
        );
        Ok(Self {
            now: (settings.clock)(),
            clock: settings.clock,
            number: ears.number,
            spoken: settings.spoken,
            home: settings.home,
            limits: settings.limits,
            lock,
            door_for_viewers: ears.door_for_viewers,
            #[cfg(unix)]
            door_for_acts: ears.door_for_acts,
            waiting: ears.waiting,
            signals: ears.signals,
            input_of_its_life: ears.input_of_its_life,
            programs: Programs::new(programs::Settings {
                #[cfg(unix)]
                helper: settings.helper,
                #[cfg(unix)]
                socket: socket_for_viewers_in(&settings.folder),
                environment: settings.environment,
                open_files: limit_before,
                most_terminals: settings.limits.terminals,
                at_the_end_of_a_program: ears.at_the_end_of_a_program,
            }),
            rooms: Rooms::default(),
            processes: Processes::beside(outlived_a_kill, settings.ps),
            tabs,
            terminals: Terminals::whose_engines_are_numbered_after(
                ears.number_before_the_first_engine,
            ),
            sizes_tried: BTreeMap::new(),
            sizes_that_stay: BTreeSet::new(),
            #[cfg(unix)]
            handing_on: HandingOn::from_the_folder(&settings.folder, settings.words),
            keeping,
            saves: Saves::default(),
            log,
            #[cfg(unix)]
            awake: Awake::kept_by(settings.caffeinate),
            connections: BTreeMap::new(),
            connections_made: 0,
            moments: 0,
            leaving: Vec::new(),
            #[cfg(unix)]
            acts,
            #[cfg(unix)]
            channels: Channels::default(),
            ends_by: None,
        })
    }
}
