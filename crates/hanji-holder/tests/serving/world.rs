#![cfg(test)]

use std::env;
use std::fs::{self, Permissions};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::programs::{OpenFiles, Person};
use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::versions::SPOKEN;
use hanji_protocol::viewer::{FromViewer, Prompt, Secret, SendText, Session, Tell};
use rustix::process::{Pid, Signal, getuid, kill_process, test_kill_process};
use serde::Deserialize;

use crate::plan::{
    CLOCK_STANDS_STILL, FOLDER_OF_THE_TEST, HOLDER_IS_AT_REST, HOLDER_RESTS, LEAD_OF_THE_CLOCK,
    PLAN, Plan, RECORDS_DO_NOT_RETURN, SOCKET_FOR_DEVICES, time_of_an_instant,
};
use crate::viewer::Viewer;

pub const PATIENCE: Duration = Duration::from_mins(2);
const OPEN_FILES_OF_THE_TESTS: u64 = 4_096;

pub const HOLDER: &str = env!("CARGO_BIN_EXE_hanji-holder-of-a-test");
const PAUSE: Duration = Duration::from_millis(5);
const LONGEST_TURN_OF_A_HOLDER_WITH_NOTHING_TO_DO: Duration = Duration::from_millis(500);
const PLAIN_PROMPT: &str = "PS1='> '\n";

#[derive(Clone, PartialEq, Eq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct LogLine {
    pub kind: String,
    pub process: Option<i32>,
    pub result: Option<String>,
    pub limit: Option<String>,
    pub length: Option<usize>,
    pub version: Option<String>,
    pub status: Option<u8>,
    pub viewer: Option<u64>,
    pub dropped_before: Option<u64>,
    pub step: Option<HandoverStep>,
    pub session: Option<String>,
    pub bytes: Option<usize>,
}

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HandoverStep {
    Asked,
    Refused(String),
    StateWritten,
    TrialSucceeded,
    PlaceGivenUp,
    NewVersionNotStarted,
    TookOver,
    ScreenLost,
}

pub struct World {
    pub base: PathBuf,
    pub plan: Plan,
    pub program: PathBuf,
    pub limit_of_open_files: Option<&'static str>,
    holder: Option<Child>,
    lead: Duration,
}

pub fn write_program(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, Permissions::from_mode(0o755)).unwrap();
}

pub fn process_numbered(number: i32) -> Pid {
    Pid::from_raw(number).unwrap()
}

pub fn is_there(process: i32) -> bool {
    test_kill_process(process_numbered(process)).is_ok()
}

pub fn send_signal(process: i32, signal: Signal) {
    kill_process(process_numbered(process), signal).unwrap();
}

pub fn wait_until(what: &str, mut is_so: impl FnMut() -> bool) {
    let began = Instant::now();
    while !is_so() {
        assert!(began.elapsed() < PATIENCE, "waited for {what}");
        thread::sleep(PAUSE);
    }
}

fn close_the_readers_of(holder: &mut Child) {
    drop((holder.stdout.take(), holder.stderr.take()));
}

pub fn wait_until_it_is_gone(process: i32) {
    wait_until("the end of a process", || !is_there(process));
}

pub fn sending(session: &str, text: &str) -> impl FnOnce(RequestNumber) -> FromViewer {
    let (session, text) = (session.to_owned(), text.to_owned());
    |request| {
        FromViewer::SendText(SendText {
            request,
            session,
            text,
        })
    }
}

fn short_enough_for_a_socket(name: &str) -> String {
    let hasher = BuildHasherDefault::<DefaultHasher>::default();
    format!("{:x}", hasher.hash_one(name))
}

impl World {
    pub fn planned(name: &str) -> Self {
        OpenFiles::of_this_process()
            .raised_to(OPEN_FILES_OF_THE_TESTS)
            .set()
            .unwrap();
        let temporary = fs::canonicalize(env::temp_dir()).unwrap();
        let name = short_enough_for_a_socket(name);
        let base = temporary.join(format!("hs-{}-{name}", process::id()));
        let home = base.join("home");
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join(".zshrc"), PLAIN_PROMPT).unwrap();
        let plan = Plan {
            folder: base.join("held"),
            log: base.join("logs/holder.log"),
            person: Person {
                name: "ada".to_owned(),
                home,
                shell: "/bin/zsh".into(),
            },
            user: getuid().as_raw(),
            caffeinate: base.join("caffeinate"),
            ps: "/bin/ps".into(),
            lowest_version: SPOKEN.lowest,
            highest_version: SPOKEN.highest,
            terminals: 128,
            viewers: 16,
            connections_beside_the_viewers: 64,
        };
        Self {
            base,
            plan,
            program: HOLDER.into(),
            limit_of_open_files: None,
            holder: None,
            lead: Duration::ZERO,
        }
    }

    pub fn named(name: &str) -> Self {
        let mut world = Self::planned(name);
        world.start();
        world
    }

    pub fn home(&self) -> &Path {
        &self.plan.person.home
    }

    pub fn socket(&self) -> PathBuf {
        self.plan.folder.join("holder.sock")
    }

    pub fn socket_for_acts(&self) -> PathBuf {
        self.plan.folder.join("trust.sock")
    }

    pub fn one_more_holder(&self) -> Child {
        let mut command = match self.limit_of_open_files {
            None => Command::new(&self.program),
            Some(limit) => {
                let mut shell = Command::new("/bin/sh");
                shell.args(["-c", &format!("ulimit {limit}; exec '{HOLDER}'")]);
                shell
            }
        };
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env(PLAN, serde_json::to_string(&self.plan).unwrap())
            .env(FOLDER_OF_THE_TEST, &self.base)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut holder = command.spawn().unwrap();
        close_the_readers_of(&mut holder);
        holder
    }

    pub fn start(&mut self) {
        self.holder = Some(self.one_more_holder());
        self.wait_until_it_listens();
    }

    pub fn is_served_by(&mut self, holder: Child) {
        self.holder = Some(holder);
    }

    pub fn wait_until_it_listens(&self) {
        wait_until("a holder that listens", || {
            UnixStream::connect(self.socket()).is_ok()
        });
    }

    pub fn holder(&self) -> i32 {
        self.holder.as_ref().unwrap().id().try_into().unwrap()
    }

    pub fn wait_for_the_end(&mut self) -> ExitStatus {
        let mut holder = self.holder.take().unwrap();
        let began = Instant::now();
        loop {
            if let Some(status) = holder.try_wait().unwrap() {
                return status;
            }
            assert!(began.elapsed() < PATIENCE, "the holder did not end");
            thread::sleep(PAUSE);
        }
    }

    pub fn end(&mut self) -> ExitStatus {
        send_signal(self.holder(), Signal::TERM);
        self.wait_for_the_end()
    }

    pub fn kill(&mut self) {
        send_signal(self.holder(), Signal::KILL);
        self.wait_for_the_end();
    }

    pub fn start_again(&mut self) {
        self.end();
        self.start();
    }

    pub fn adds_to_the_programs_in_the_records(&self, program: &str) {
        let records = self
            .file("held/records.json")
            .split_whitespace()
            .collect::<String>();
        let programs = format!("\"programs\":[{program}]");
        let changed = records.replace("\"programs\":[]", &programs);
        assert!(changed.contains(&programs), "{records}");
        fs::write(self.plan.folder.join("records.json"), changed).unwrap();
    }

    pub fn holds(&self, name: &str) {
        fs::write(self.base.join(name), "").unwrap();
        self.wake();
    }

    pub fn holds_no_more(&self, name: &str) {
        fs::remove_file(self.base.join(name)).unwrap();
        self.wake();
    }

    pub fn lets_the_holder_rest(&self) {
        self.holds(HOLDER_RESTS);
        wait_until("a holder at rest", || {
            self.base.join(HOLDER_IS_AT_REST).exists()
        });
    }

    pub fn wakes_by_itself_within(&self, time: Duration) -> bool {
        let is_at_rest = self.base.join(HOLDER_IS_AT_REST);
        thread::sleep(LONGEST_TURN_OF_A_HOLDER_WITH_NOTHING_TO_DO);
        fs::remove_file(&is_at_rest).unwrap_or_default();
        fs::write(self.base.join(HOLDER_RESTS), "").unwrap();
        thread::sleep(time);
        let woke = is_at_rest.exists();
        fs::remove_file(self.base.join(HOLDER_RESTS)).unwrap();
        woke
    }

    pub fn wake(&self) {
        drop(UnixStream::connect(self.socket()));
    }

    pub fn stops_the_clock(&self) {
        let beside = self.base.join("next-stop-of-the-clock");
        let since = time_of_an_instant().as_nanos().to_string();
        fs::write(&beside, since).unwrap();
        fs::rename(beside, self.base.join(CLOCK_STANDS_STILL)).unwrap();
        self.wake();
    }

    pub fn time_passes(&mut self, time: Duration) {
        self.lead += time;
        let beside = self.base.join("next-lead");
        fs::write(&beside, self.lead.as_millis().to_string()).unwrap();
        fs::rename(beside, self.base.join(LEAD_OF_THE_CLOCK)).unwrap();
        self.wake();
    }

    pub fn viewer(&self) -> Viewer {
        Viewer::attached_over(self.connection())
    }

    pub fn connection(&self) -> UnixStream {
        UnixStream::connect(self.socket()).unwrap()
    }

    pub fn reporter(&self) -> Viewer {
        Viewer::over(self.connection(), Purpose::Report)
    }

    pub fn secret_in(&self, file: &str) -> String {
        self.wait_for_the_file(file, "\n");
        self.file(file).trim().to_owned()
    }

    fn agent_reports(&self, make: impl FnOnce(RequestNumber) -> FromViewer) {
        assert_eq!(self.reporter().ask(make), Outcome::Accepted);
    }

    pub fn agent_reports_the_session(&self, file_of_its_secret: &str, session: &str) {
        let secret = Secret::new(self.secret_in(file_of_its_secret));
        self.agent_reports(|request| {
            FromViewer::Session(Session {
                request,
                secret,
                session: session.to_owned(),
                prompt: Some(Prompt {
                    text: String::new(),
                    folder: None,
                }),
            })
        });
    }

    pub fn agent_reports_the_prompt(&self, file_of_its_secret: &str, prompt: Prompt) {
        let secret = Secret::new(self.secret_in(file_of_its_secret));
        self.agent_reports(|request| {
            FromViewer::Session(Session {
                request,
                secret,
                session: "s1".to_owned(),
                prompt: Some(prompt),
            })
        });
    }

    pub fn agent_tells(&self, file_of_its_secret: &str, texts: (Option<&str>, Option<&str>)) {
        let secret = Secret::new(self.secret_in(file_of_its_secret));
        self.agent_reports(|request| {
            FromViewer::Tell(Tell {
                request,
                secret,
                asked: texts.0.map(str::to_owned),
                place: texts.1.map(str::to_owned),
            })
        });
    }

    pub fn sends_a_text(&self, session: &str, text: &str) -> Outcome {
        self.reporter().ask(sending(session, text))
    }

    pub fn channel(&self) -> UnixStream {
        let door = self.base.join(SOCKET_FOR_DEVICES);
        let mut stream = None;
        wait_until("the door for devices", || {
            stream = UnixStream::connect(&door).ok();
            stream.is_some()
        });
        self.wake();
        stream.unwrap()
    }

    pub fn device(&self) -> Viewer {
        Viewer::attached_over(self.channel())
    }

    pub fn log(&self) -> Vec<LogLine> {
        self.text_of_the_log()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub fn text_of_the_log(&self) -> String {
        match fs::read_to_string(&self.plan.log) {
            Ok(text) => text,
            Err(cause) if cause.kind() == ErrorKind::NotFound => String::new(),
            Err(cause) => panic!("the log was not read: {cause}"),
        }
    }

    pub fn wait_for_the_log(&self, what: &str, is_it: impl Fn(&LogLine) -> bool) {
        wait_until(what, || self.log().iter().any(&is_it));
    }

    pub fn file(&self, name: &str) -> String {
        fs::read_to_string(self.base.join(name)).unwrap_or_default()
    }

    pub fn path(&self, name: &str) -> String {
        self.base.join(name).to_str().unwrap().to_owned()
    }

    pub fn wait_for_the_file(&self, name: &str, text: &str) {
        wait_until(&format!("{text:?} in {name}"), || {
            self.file(name).contains(text)
        });
    }

    fn told_of_the_holder_by(&self, command: &mut Command) -> String {
        let told = command
            .arg("-p")
            .arg(self.holder().to_string())
            .output()
            .unwrap();
        String::from_utf8(told.stdout).unwrap()
    }

    pub fn terminals_that_it_holds(&self) -> usize {
        self.told_of_the_holder_by(Command::new("/usr/sbin/lsof").arg("-n"))
            .matches("/dev/ptmx")
            .count()
    }

    pub fn descriptors_that_it_holds(&self) -> usize {
        self.told_of_the_holder_by(Command::new("/usr/sbin/lsof").args(["-n", "-F", "f"]))
            .lines()
            .filter(|line| line.starts_with('f'))
            .count()
    }

    pub fn children_that_it_has(&self) -> usize {
        let told = Command::new("/usr/bin/pgrep")
            .args(["-P", &self.holder().to_string()])
            .output()
            .unwrap();
        String::from_utf8(told.stdout).unwrap().lines().count()
    }

    pub fn time_that_it_computed(&self) -> String {
        self.told_of_the_holder_by(Command::new("/bin/ps").args(["-o", "cputime="]))
    }

    pub fn programs_that_ran(&self) -> Vec<i32> {
        self.log()
            .iter()
            .filter(|line| line.kind == "program-started")
            .filter_map(|line| line.process)
            .collect()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        for name in [RECORDS_DO_NOT_RETURN, HOLDER_RESTS] {
            fs::remove_file(self.base.join(name)).unwrap_or_default();
        }
        if let Some(mut holder) = self.holder.take() {
            drop(holder.stdin.take());
            holder.wait().unwrap_or_default();
        }
        fs::remove_dir_all(&self.base).unwrap_or_default();
    }
}
