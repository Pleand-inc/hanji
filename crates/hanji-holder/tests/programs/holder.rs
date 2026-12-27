#![cfg(test)]

use std::collections::BTreeMap;
use std::env;
use std::fs::{self, Permissions};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process;
use std::time::{Duration, Instant};

use hanji_holder::programs::{
    Answer, Command, End, Happened, OpenFiles, Person, Programs, Reason, Report, Room, RunNumber,
    Settings, StartRequest, TerminalNumber, Variables, Wait, Wanted,
};
use hanji_system::{Interests, Waiting, Wakes};
use rustix::process::{Pid, Signal, kill_process, test_kill_process};
use signal_hook::SigId;
use signal_hook::consts::SIGCHLD;
use signal_hook::low_level::{pipe, unregister};

pub const PROBE: &str = env!("CARGO_BIN_EXE_hanji-holder-probe");
pub const ZSH: &str = "/bin/zsh";
pub const BASH: &str = "/bin/bash";
pub const NUMBERED_PROMPTS: &str = "PS1=''; precmd() { print \"prompt $((++prompts)) in $PWD\" }\n";
pub const ROOM: Room = Room {
    columns: 80,
    rows: 24,
    cell_width: 8,
    cell_height: 16,
};

const PATIENCE: Duration = Duration::from_mins(1);
const LONGEST_WAIT: Duration = Duration::from_millis(5);
const MOST_KEPT_OUTPUT: usize = 4 * 1_024 * 1_024;
const QUESTION_FOR_THE_CURSOR: &[u8] = b"\x1b[6n";
const REPLY_WITH_THE_CURSOR: &[u8] = b"\x1b[1;1R";
const ACCEPTED: &[u8] = b"+";
const REFUSED: &[u8] = b"-";

pub struct Plan {
    pub name: &'static str,
    pub shell: PathBuf,
    pub environment: Vec<(&'static str, &'static str)>,
    pub settings_of_the_helper: Option<&'static str>,
    pub open_files: OpenFiles,
    pub most_terminals: usize,
}

impl Plan {
    pub fn named(name: &'static str) -> Self {
        Self {
            name,
            shell: ZSH.into(),
            environment: Vec::new(),
            settings_of_the_helper: None,
            open_files: OpenFiles::of_this_process(),
            most_terminals: 128,
        }
    }
}

pub struct Holder {
    pub programs: Programs,
    pub happened: Vec<Happened>,
    pub folder: PathBuf,
    pub home: PathBuf,
    pub patience: Duration,
    printed: BTreeMap<TerminalNumber, Vec<u8>>,
    replies: BTreeMap<TerminalNumber, usize>,
    listener: UnixListener,
    children: UnixStream,
    registration: SigId,
    waiting: Waiting,
    ahead: Duration,
    terminals: u64,
}

pub fn write_program(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::set_permissions(path, Permissions::from_mode(0o755)).unwrap();
}

fn folder_named(name: &str) -> PathBuf {
    let temporary = fs::canonicalize(env::temp_dir()).unwrap();
    let folder = temporary.join(format!("hanji-{}-{name}", process::id()));
    fs::create_dir_all(folder.join("home")).unwrap();
    folder
}

fn helper_of(plan: &Plan, folder: &Path) -> PathBuf {
    let Some(settings) = plan.settings_of_the_helper else {
        return PROBE.into();
    };
    let helper = folder.join("helper");
    write_program(
        &helper,
        &format!("#!/bin/sh\n{settings}\nexec '{PROBE}' \"$@\"\n"),
    );
    helper
}

fn environment_of(plan: &Plan, person: &Person) -> Variables {
    let mut variables = Variables::from([
        ("PATH".into(), "/usr/bin:/bin:/usr/sbin:/sbin".into()),
        (
            "PROBE_PERSON".into(),
            serde_json::to_string(person).unwrap().into(),
        ),
    ]);
    for (name, value) in &plan.environment {
        variables.insert(name.into(), value.into());
    }
    variables
}

fn report_from(stream: &UnixStream) -> Option<Report> {
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).ok()?;
    serde_json::from_str(&line).ok()
}

fn count_of_questions(output: &[u8]) -> usize {
    output
        .windows(QUESTION_FOR_THE_CURSOR.len())
        .filter(|window| *window == QUESTION_FOR_THE_CURSOR)
        .count()
}

pub fn command(words: &[&str]) -> Wanted {
    Wanted::Agent(Command {
        program: words[0].to_owned(),
        arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
    })
}

pub fn lines_of(line: &str) -> Wanted {
    command(&["/bin/sh", "-c", line])
}

pub fn process_numbered(number: i32) -> Pid {
    Pid::from_raw(number).unwrap()
}

pub fn send_signal(process: i32, signal: Signal) {
    kill_process(process_numbered(process), signal).unwrap();
}

pub fn is_there(process: i32) -> bool {
    test_kill_process(process_numbered(process)).is_ok()
}

pub fn told_by_ps(process: i32, column: &str) -> String {
    let told = process::Command::new("/bin/ps")
        .args(["-o", &format!("{column}="), "-p", &process.to_string()])
        .output()
        .unwrap();
    String::from_utf8(told.stdout).unwrap().trim().to_owned()
}

pub fn is_stopped(process: i32) -> bool {
    told_by_ps(process, "stat").starts_with('T')
}

impl Holder {
    pub fn new(plan: &Plan) -> Self {
        let folder = folder_named(plan.name);
        let home = folder.join("home");
        let socket = folder.join("s");
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let (children, sender) = UnixStream::pair().unwrap();
        children.set_nonblocking(true).unwrap();
        let person = Person {
            name: "ada".to_owned(),
            home: home.clone(),
            shell: plan.shell.clone(),
        };
        let (_, at_the_end_of_a_program) = Wakes::pair().unwrap();
        Self {
            programs: Programs::new(Settings {
                helper: helper_of(plan, &folder),
                socket,
                environment: environment_of(plan, &person),
                open_files: plan.open_files,
                most_terminals: plan.most_terminals,
                at_the_end_of_a_program,
            }),
            happened: Vec::new(),
            folder,
            home,
            patience: PATIENCE,
            printed: BTreeMap::new(),
            replies: BTreeMap::new(),
            listener,
            children,
            registration: pipe::register(SIGCHLD, sender).unwrap(),
            waiting: Waiting::new().unwrap(),
            ahead: Duration::ZERO,
            terminals: 0,
        }
    }

    pub fn write_in_the_home(&self, file: &str, text: &str) {
        let path = self.home.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn now(&self) -> Instant {
        Instant::now() + self.ahead
    }

    pub fn set_the_clock_ahead(&mut self, by: Duration) {
        self.ahead += by;
        let happened = self.programs.time_passed(self.now());
        self.take(happened);
    }

    pub fn start(&mut self, request: StartRequest) -> Answer {
        self.printed.remove(&request.terminal);
        self.replies.remove(&request.terminal);
        let now = self.now();
        self.programs.start(request, now).unwrap()
    }

    pub fn request(&mut self, wanted: Wanted, folder: &str) -> StartRequest {
        self.terminals += 1;
        StartRequest {
            terminal: TerminalNumber(self.terminals),
            wanted,
            folder: folder.to_owned(),
            room: ROOM,
        }
    }

    pub fn begin(&mut self, wanted: Wanted) -> TerminalNumber {
        let request = self.request(wanted, "/usr/share");
        let terminal = request.terminal;
        self.start(request);
        terminal
    }

    pub fn run(&mut self, wanted: Wanted) -> TerminalNumber {
        let terminal = self.begin(wanted);
        self.until_it_runs(terminal);
        terminal
    }

    pub fn close(&mut self, terminal: TerminalNumber) {
        let now = self.now();
        assert!(self.programs.close(terminal, now));
    }

    pub fn send(&mut self, terminal: TerminalNumber, input: &[u8]) {
        self.programs.input(terminal, input).unwrap();
    }

    pub fn bytes(&self, terminal: TerminalNumber) -> &[u8] {
        self.printed.get(&terminal).map_or(&[], Vec::as_slice)
    }

    pub fn text(&self, terminal: TerminalNumber) -> String {
        String::from_utf8_lossy(self.bytes(terminal)).into_owned()
    }

    fn reply_to_the_questions(&mut self, terminal: TerminalNumber) {
        let asked = count_of_questions(self.bytes(terminal));
        let answered = self.replies.entry(terminal).or_default();
        while *answered < asked {
            self.programs
                .reply(terminal, REPLY_WITH_THE_CURSOR)
                .unwrap();
            *answered += 1;
        }
    }

    pub fn answered_questions(&self, terminal: TerminalNumber) -> usize {
        self.replies.get(&terminal).copied().unwrap_or_default()
    }

    fn take(&mut self, happened: impl IntoIterator<Item = Happened>) {
        for one in happened {
            if let Happened::Printed { terminal, bytes } = one {
                let printed = self.printed.entry(terminal).or_default();
                printed.extend(bytes);
                if printed.len() > MOST_KEPT_OUTPUT {
                    printed.drain(..MOST_KEPT_OUTPUT / 2);
                } else if printed.contains(&b'\x1b') {
                    self.reply_to_the_questions(terminal);
                }
            } else {
                self.happened.push(one);
            }
        }
    }

    fn ready_among(&self, waits: &[Wait]) -> Vec<RunNumber> {
        let watched: Vec<_> = waits
            .iter()
            .filter(|wait| wait.for_output)
            .map(|wait| wait.run)
            .collect();
        let sources: Vec<_> = watched
            .into_iter()
            .filter_map(|run| self.programs.source_of(run).map(|source| (run, source)))
            .collect();
        let mut interests = Interests::default();
        interests.wait_to_read(&self.listener);
        interests.wait_to_read(&self.children);
        for (_, source) in &sources {
            interests.wait_to_read(source);
        }
        let ready = self
            .waiting
            .until_one_is_ready(&interests, Some(LONGEST_WAIT))
            .unwrap();
        sources
            .into_iter()
            .filter(|(_, source)| ready.reads(source))
            .map(|(run, _)| run)
            .collect()
    }

    fn let_the_programs_go(&mut self) {
        let waits = self.programs.waits();
        let now = self.now();
        for run in self.ready_among(&waits) {
            self.programs.output_is_ready(run, now);
        }
        self.programs.children_changed(now);
        self.programs.time_passed(now);
    }

    fn hear_the_reports(&mut self) {
        while let Ok((mut stream, _)) = self.listener.accept() {
            stream.set_nonblocking(false).unwrap();
            let told = report_from(&stream).and_then(|report| self.programs.told(&report));
            let answer = if told.is_some() { ACCEPTED } else { REFUSED };
            let written = stream.write_all(answer);
            let runs = matches!(told, Some(Happened::Runs { .. }));
            assert!(
                written.is_ok() || !runs,
                "the helper left before its answer"
            );
            self.take(told);
        }
    }

    pub fn step(&mut self) {
        let waits = self.programs.waits();
        for run in self.ready_among(&waits) {
            let happened = self.programs.output_is_ready(run, self.now());
            self.take(happened);
        }
        for wait in waits.iter().filter(|wait| wait.for_room) {
            self.programs.room_is_ready(wait.run);
        }
        self.hear_the_reports();
        let mut signals = [0; 64];
        if self.children.read(&mut signals).is_ok() {
            let happened = self.programs.children_changed(self.now());
            self.take(happened);
        }
        let happened = self.programs.time_passed(self.now());
        self.take(happened);
    }

    fn all_text(&self) -> String {
        let texts: Vec<_> = self
            .printed
            .keys()
            .map(|terminal| format!("{terminal:?}: {}", self.text(*terminal)))
            .collect();
        texts.join("\n")
    }

    pub fn until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        let began = Instant::now();
        while !is_so(self) {
            assert!(
                began.elapsed() < self.patience,
                "waited for {what}\n{:?}\n{}",
                self.happened,
                self.all_text()
            );
            self.step();
        }
    }

    pub fn go_on_for(&mut self, time: Duration) {
        let began = Instant::now();
        while began.elapsed() < time {
            self.step();
        }
    }

    pub fn until_it_shows(&mut self, terminal: TerminalNumber, text: &str) {
        self.until(text, |holder| holder.text(terminal).contains(text));
    }

    pub fn runs(&self, terminal: TerminalNumber) -> bool {
        self.happened
            .iter()
            .any(|one| matches!(one, Happened::Runs { terminal: its, .. } if *its == terminal))
    }

    pub fn until_it_runs(&mut self, terminal: TerminalNumber) {
        self.until("a program that runs", |holder| holder.runs(terminal));
    }

    pub fn end_of(&self, terminal: TerminalNumber) -> Option<End> {
        self.happened.iter().rev().find_map(|one| match one {
            Happened::Ended { terminal: its, end } => (*its == terminal).then_some(*end),
            Happened::Runs { .. } | Happened::NotStarted { .. } | Happened::Printed { .. } => None,
        })
    }

    pub fn until_it_ended(&mut self, terminal: TerminalNumber) -> End {
        self.until("an end", |holder| holder.end_of(terminal).is_some());
        self.end_of(terminal).unwrap()
    }

    pub fn reason_of(&self, terminal: TerminalNumber) -> Option<Reason> {
        self.happened.iter().rev().find_map(|one| match one {
            Happened::NotStarted {
                terminal: its,
                reason,
            } => (*its == terminal).then_some(*reason),
            Happened::Runs { .. } | Happened::Ended { .. } | Happened::Printed { .. } => None,
        })
    }

    pub fn until_it_failed(&mut self, terminal: TerminalNumber) -> Reason {
        self.until("a failed start", |holder| {
            holder.reason_of(terminal).is_some()
        });
        self.reason_of(terminal).unwrap()
    }

    pub fn until_nothing_is_open(&mut self) {
        self.until("each pseudo-terminal given back", |holder| {
            holder.programs.pseudo_terminals() == 0
        });
    }

    pub fn until_the_program_is(&mut self, terminal: TerminalNumber, file: &str) {
        self.until(file, |holder| {
            let process = holder.programs.process_of(terminal).unwrap();
            told_by_ps(process, "comm") == file
        });
    }

    pub fn number_in(&mut self, file: &str) -> i32 {
        let path = self.folder.join(file);
        self.until(file, |_| {
            fs::read_to_string(&path).is_ok_and(|text| text.trim().parse::<i32>().is_ok())
        });
        fs::read_to_string(&path).unwrap().trim().parse().unwrap()
    }

    pub fn until_it_is_gone(&mut self, process: i32) {
        self.until("the end of a process", |_| !is_there(process));
    }
}

impl Drop for Holder {
    fn drop(&mut self) {
        let now = self.now();
        for terminal in 1..=self.terminals {
            self.programs.close(TerminalNumber(terminal), now);
        }
        self.ahead += Duration::from_secs(6);
        let began = Instant::now();
        while !self.programs.is_settled() && began.elapsed() < Duration::from_secs(5) {
            self.let_the_programs_go();
        }
        unregister(self.registration);
        if let Err(cause) = fs::remove_dir_all(&self.folder) {
            eprintln!("{} was left: {cause}", self.folder.display());
        }
    }
}
