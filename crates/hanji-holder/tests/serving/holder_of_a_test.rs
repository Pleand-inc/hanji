#[path = "plan.rs"]
mod plan;

use std::env;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::ops::Range;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;
use std::os::unix::process::CommandExt;
use std::panic;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_engine::terminal::{
    Failure as FailureOfAnEngine, Numbering, ReadHistory, ReadScreen, Size, Terminal,
};
use hanji_holder::agent_commands::{self, AgentCommand, TELL};
use hanji_holder::programs::helper::{self, Step};
use hanji_holder::programs::{AGENT_SECRET, Person};
use hanji_holder::records::{Disk, SystemDisk};
use hanji_holder::serving::{
    self, Engine, Going, Holder, Limits, Settings, TAKE_OVER, TRIAL, socket_for_viewers_in,
    tell_the_holder, try_the_state,
};
use hanji_protocol::versions::Versions;
use hanji_system::{Caller, Listener, User};

use plan::{
    A_SCREEN_GOT_NO_MEMORY, BYTES_ADDED_TO_A_LARGE_STATE, CLOCK_STANDS_STILL, FOLDER_OF_THE_TEST,
    HOLDER_IS_AT_REST, HOLDER_RESTS, IS_OPEN_TO_OTHERS, LEAD_OF_THE_CLOCK, LOG_FINDS_NO_ROOM,
    NO_MEMORY_FOR_A_HISTORY, NO_MEMORY_FOR_A_SCREEN, NO_MEMORY_FOR_A_SIZE, NO_MEMORY_FOR_A_STATE,
    NO_MEMORY_FOR_A_TERMINAL, NO_MEMORY_IN_A_TRIAL, NO_STATE_GETS_WRITTEN, PLAN, Plan,
    RECORDS_DO_NOT_RETURN, RECORDS_FIND_NO_ROOM, SHARED_PART_GETS_DAMAGED, SOCKET_FOR_DEVICES,
    STATE_IS_WRITTEN_IN_PART, TITLE_OF_A_SCREEN_THAT_GETS_DAMAGED,
    TITLE_OF_A_SCREEN_THAT_GETS_NO_MEMORY, TITLE_OF_A_SCREEN_THAT_IS_NEVER_WRITTEN,
    TITLE_OF_A_SCREEN_THAT_IS_READ_SLOWLY, TITLE_OF_A_SCREEN_WITH_A_LARGE_STATE,
    USER_IS_NOT_LOOKED_UP, WORDS_THAT_MAKE_THE_ENGINE_FAIL, time_of_an_instant,
};

const PAUSE: Duration = Duration::from_millis(5);
const LONGER_THAN_A_SCREEN_MAY_TAKE: Duration = Duration::from_secs(60);
const DAMAGE_THE_SHARED_PART: &str = "--damage-the-shared-part";
const SHARED_PART_IS_DAMAGED: &str = "shared-part-is-damaged";
const STEP_AFTER_WHICH_IT_IS_DAMAGED: &str = "place-given-up";
const PLACE_OF_THE_DAMAGE_BEFORE_THE_END: u64 = 20;
const END_OF_A_LARGE_STATE: &[u8] = b"the end of a large state";

enum Failure {
    NoPlan(env::VarError),
    PlanNotRead(serde_json::Error),
    NoUser(hanji_system::Failure),
    NotDone(io::Error),
    NoDoor(hanji_system::Failure),
    NotStarted(helper::Failure),
    NotServed(serving::Failure),
    NotTold(agent_commands::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPlan(cause) => write!(formatter, "no plan: {cause}"),
            Self::PlanNotRead(cause) => write!(formatter, "the plan was not read: {cause}"),
            Self::NoUser(cause) => write!(formatter, "the user was not found: {cause}"),
            Self::NotDone(cause) => write!(formatter, "not done: {cause}"),
            Self::NoDoor(cause) => write!(formatter, "no door for the devices: {cause}"),
            Self::NotStarted(cause) => write!(formatter, "not started: {cause}"),
            Self::NotServed(cause) => write!(formatter, "not served: {cause}"),
            Self::NotTold(cause) => write!(formatter, "not told: {cause}"),
        }
    }
}

fn in_the_folder(name: &str) -> PathBuf {
    env::var_os(FOLDER_OF_THE_TEST)
        .map_or_default(PathBuf::from)
        .join(name)
}

fn is_told(name: &str) -> bool {
    in_the_folder(name).exists()
}

fn rest_while_it_is_told() {
    while is_told(HOLDER_RESTS) {
        fs::write(in_the_folder(HOLDER_IS_AT_REST), "").unwrap_or_default();
        thread::sleep(PAUSE);
    }
}

fn time_that_the_clock_stands_still() -> Duration {
    fs::read_to_string(in_the_folder(CLOCK_STANDS_STILL))
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .map_or(Duration::ZERO, |since| {
            time_of_an_instant().saturating_sub(Duration::from_nanos(since))
        })
}

fn now() -> Instant {
    rest_while_it_is_told();
    let stands = time_that_the_clock_stands_still();
    let now = Instant::now();
    let now = now.checked_sub(stands).unwrap_or(now);
    let lead = fs::read_to_string(in_the_folder(LEAD_OF_THE_CLOCK))
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or_default();
    now + Duration::from_millis(lead)
}

fn plan() -> Result<Plan, Failure> {
    let text = env::var(PLAN).map_err(Failure::NoPlan)?;
    serde_json::from_str(&text).map_err(Failure::PlanNotRead)
}

fn person() -> Result<Person, hanji_system::Failure> {
    while is_told(USER_IS_NOT_LOOKED_UP) {
        thread::sleep(PAUSE);
    }
    plan()
        .map(|plan| plan.person)
        .map_err(|failure| io::Error::other(failure.to_string()).into())
}

#[derive(Debug)]
struct EngineOfATest(Terminal);

fn gets_memory_unless(name: &str) -> Result<(), FailureOfAnEngine> {
    let wanted = if is_told(name) { usize::MAX } else { 0 };
    Vec::<u8>::new()
        .try_reserve(wanted)
        .map_err(FailureOfAnEngine::NoMemory)
}

fn first_word() -> Option<String> {
    env::args().nth(1)
}

fn gets_memory_never() -> Result<(), FailureOfAnEngine> {
    Vec::<u8>::new()
        .try_reserve(usize::MAX)
        .map_err(FailureOfAnEngine::NoMemory)
}

fn made_large(mut state: Vec<u8>) -> Result<Vec<u8>, FailureOfAnEngine> {
    let length = state.len();
    let end = [&length.to_le_bytes(), END_OF_A_LARGE_STATE].concat();
    state
        .try_reserve_exact(BYTES_ADDED_TO_A_LARGE_STATE + end.len())
        .map_err(FailureOfAnEngine::NoMemory)?;
    state.extend_from_slice(&vec![0; BYTES_ADDED_TO_A_LARGE_STATE]);
    state.extend_from_slice(&end);
    Ok(state)
}

fn without_what_made_it_large(state: &[u8]) -> &[u8] {
    state
        .strip_suffix(END_OF_A_LARGE_STATE)
        .and_then(<[u8]>::split_last_chunk)
        .and_then(|(large, length)| large.get(..usize::from_le_bytes(*length)))
        .unwrap_or(state)
}

impl Engine for EngineOfATest {
    fn of_size(size: Size) -> Result<Self, FailureOfAnEngine> {
        gets_memory_unless(NO_MEMORY_FOR_A_TERMINAL)?;
        Terminal::new(size).map(Self)
    }

    fn read_the_state(state: &[u8]) -> Result<Self, FailureOfAnEngine> {
        if first_word().as_deref() == Some(TRIAL) {
            gets_memory_unless(NO_MEMORY_IN_A_TRIAL)?;
        }
        let state = without_what_made_it_large(state);
        let terminal = Terminal::read_the_state(state)?;
        if first_word().as_deref() == Some(TAKE_OVER) {
            match terminal.title() {
                TITLE_OF_A_SCREEN_THAT_GETS_DAMAGED => {
                    let half = state.get(..state.len() / 2).unwrap_or_default();
                    return Terminal::read_the_state(half).map(Self);
                }
                TITLE_OF_A_SCREEN_THAT_GETS_NO_MEMORY => gets_memory_never()?,
                TITLE_OF_A_SCREEN_THAT_IS_READ_SLOWLY => {
                    thread::sleep(LONGER_THAN_A_SCREEN_MAY_TAKE);
                }
                _ => {}
            }
        }
        Ok(Self(terminal))
    }

    fn write_the_state(&self) -> Result<Vec<u8>, FailureOfAnEngine> {
        while is_told(NO_STATE_GETS_WRITTEN) {
            thread::sleep(PAUSE);
        }
        gets_memory_unless(NO_MEMORY_FOR_A_STATE)?;
        match self.0.title() {
            TITLE_OF_A_SCREEN_WITH_A_LARGE_STATE => made_large(self.0.write_the_state()?),
            TITLE_OF_A_SCREEN_THAT_IS_NEVER_WRITTEN => {
                fs::write(in_the_folder(STATE_IS_WRITTEN_IN_PART), "").unwrap_or_default();
                loop {
                    thread::sleep(PAUSE);
                }
            }
            _ => self.0.write_the_state(),
        }
    }

    fn terminal(&self) -> &Terminal {
        &self.0
    }

    fn terminal_mut(&mut self) -> &mut Terminal {
        &mut self.0
    }

    fn take(&mut self, output: &[u8]) {
        let words = WORDS_THAT_MAKE_THE_ENGINE_FAIL.as_bytes();
        if output.windows(words.len()).any(|window| window == words) {
            panic::resume_unwind(Box::new("an engine that was built to fail"));
        }
        self.0.take(output);
    }

    fn change_the_size(&mut self, size: Size) -> Result<(), FailureOfAnEngine> {
        gets_memory_unless(NO_MEMORY_FOR_A_SIZE)?;
        self.0.change_the_size(size)
    }

    fn read_the_screen(&self, since: Option<u64>) -> Result<ReadScreen, FailureOfAnEngine> {
        gets_memory_unless(NO_MEMORY_FOR_A_SCREEN).inspect_err(|_| {
            fs::write(in_the_folder(A_SCREEN_GOT_NO_MEMORY), "").unwrap_or_default();
        })?;
        self.0.read_the_screen(since)
    }

    fn read_the_history(
        &self,
        numbering: Numbering,
        rows: &Range<u64>,
    ) -> Result<ReadHistory, FailureOfAnEngine> {
        gets_memory_unless(NO_MEMORY_FOR_A_HISTORY)?;
        self.0.read_the_history(numbering, rows)
    }
}

struct DiskOfATest;

impl Disk for DiskOfATest {
    fn read(&mut self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        SystemDisk.read(path)
    }

    fn length(&mut self, path: &Path) -> io::Result<Option<u64>> {
        SystemDisk.length(path)
    }

    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        while is_told(RECORDS_DO_NOT_RETURN) {
            thread::sleep(PAUSE);
        }
        if is_told(RECORDS_FIND_NO_ROOM) {
            return Err(ErrorKind::StorageFull.into());
        }
        SystemDisk.write(path, bytes)
    }

    fn append(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if is_told(LOG_FINDS_NO_ROOM) {
            return Err(ErrorKind::StorageFull.into());
        }
        SystemDisk.append(path, bytes)
    }

    fn synchronise(&mut self, path: &Path) -> io::Result<()> {
        SystemDisk.synchronise(path)
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.rename(from, to)
    }
}

fn state_at_the_standard_input() -> io::Result<File> {
    io::stdin().as_fd().try_clone_to_owned().map(File::from)
}

fn try_the_state_at_the_standard_input() -> io::Result<()> {
    if is_told(SHARED_PART_GETS_DAMAGED) {
        Command::new(env::current_exe()?)
            .arg(DAMAGE_THE_SHARED_PART)
            .stdin(state_at_the_standard_input()?)
            .stdout(Stdio::null())
            .process_group(0)
            .spawn()?;
    }
    let answer = try_the_state::<EngineOfATest>(state_at_the_standard_input()?);
    writeln!(io::stdout(), "{}", answer.word())
}

fn damage_the_shared_part(plan: &Plan) -> io::Result<()> {
    let state = state_at_the_standard_input()?;
    while is_told(SHARED_PART_GETS_DAMAGED) {
        let log = fs::read_to_string(&plan.log)?;
        if log.contains(STEP_AFTER_WHICH_IT_IS_DAMAGED) {
            let place = state.metadata()?.len() - PLACE_OF_THE_DAMAGE_BEFORE_THE_END;
            let mut byte = [0];
            state.read_exact_at(&mut byte, place)?;
            state.write_all_at(&byte.map(|byte| !byte), place)?;
            return fs::write(in_the_folder(SHARED_PART_IS_DAMAGED), "");
        }
        thread::sleep(PAUSE);
    }
    Ok(())
}

fn wait_for_the_damage() {
    while is_told(SHARED_PART_GETS_DAMAGED) && !is_told(SHARED_PART_IS_DAMAGED) {
        thread::sleep(PAUSE);
    }
}

fn spoken_by(plan: &Plan) -> Versions {
    Versions {
        lowest: plan.lowest_version,
        highest: plan.highest_version,
    }
}

fn settings_of(plan: Plan) -> Result<Settings, Failure> {
    Ok(Settings {
        spoken: spoken_by(&plan),
        user: User::numbered(plan.user),
        home: Person::of_the_user_database()
            .map_err(Failure::NoUser)?
            .home,
        folder: plan.folder,
        log: plan.log,
        helper: env::current_exe().map_err(Failure::NotDone)?,
        environment: env::vars_os().collect(),
        caffeinate: plan.caffeinate,
        ps: Some(plan.ps),
        limits: Limits {
            terminals: plan.terminals,
            viewers: plan.viewers,
            connections_beside_the_viewers: plan.connections_beside_the_viewers,
            ..Limits::default()
        },
        clock: now,
        ends_with_its_input: true,
        words: Vec::new(),
    })
}

fn serve(begun: Result<Holder<EngineOfATest>, serving::Failure>) -> Result<(), Failure> {
    let mut holder = match begun {
        Ok(holder) => holder,
        Err(serving::Failure::AnotherHolderRuns) => return Ok(()),
        Err(cause) => return Err(Failure::NotServed(cause)),
    };
    let place = in_the_folder(SOCKET_FOR_DEVICES);
    let devices = Listener::open(place, User::of_this_program()).map_err(Failure::NoDoor)?;
    loop {
        let going = holder.turn().map_err(Failure::NotServed)?;
        while let Caller::LetIn(channel) = devices.next_caller().map_err(Failure::NoDoor)? {
            holder.channel_opened(channel);
        }
        holder.is_open_to_other_devices(is_told(IS_OPEN_TO_OTHERS));
        if going == Going::ToItsEnd {
            holder.end(0);
            return Ok(());
        }
    }
}

fn act() -> Result<(), Failure> {
    let word = first_word();
    if let Some(step) = word.as_deref().and_then(Step::named) {
        let spoken = spoken_by(&plan()?);
        return Err(Failure::NotStarted(helper::take(step, person, |report| {
            tell_the_holder(report, spoken)
        })));
    }
    match word.as_deref() {
        Some(TELL) => AgentCommand::Tell
            .run(
                env::var_os(AGENT_SECRET).as_deref(),
                socket_for_viewers_in(&plan()?.folder),
            )
            .map_err(Failure::NotTold),
        Some(TRIAL) => try_the_state_at_the_standard_input().map_err(Failure::NotDone),
        Some(DAMAGE_THE_SHARED_PART) => damage_the_shared_part(&plan()?).map_err(Failure::NotDone),
        Some(TAKE_OVER) => {
            wait_for_the_damage();
            serve(Holder::take_over(settings_of(plan()?)?, DiskOfATest))
        }
        Some(_) | None => serve(Holder::begin(settings_of(plan()?)?, DiskOfATest)),
    }
}

pub fn main() -> ExitCode {
    match act() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            writeln!(io::stderr(), "{failure}").unwrap_or_else(drop);
            ExitCode::FAILURE
        }
    }
}
