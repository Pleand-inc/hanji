#![cfg(test)]

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::thread;
use std::time::{Duration, Instant};

use hanji_system::{
    Endpoint, Invocation, Received, StandardInput, Wakes, start_apart, take_the_standard_ends,
};

use super::console::{Console, invocation, wait_until};
use crate::room::Room;
use crate::waiting::becomes_readable;

pub const FILE: &str = "HANJI_FILE_OF_THE_TEST";
pub const FOLDER: &str = "HANJI_FOLDER_OF_THE_TEST";
pub const LINES: usize = 20_000;

const BYTES_BEFORE_THE_END: usize = 100_000;
const LONGEST_FAREWELL: Duration = Duration::from_secs(20);
const LIFE_OF_A_PROGRAM_THAT_STAYS: Duration = Duration::from_mins(1);
const TIME_TO_WRITE_THE_LAST: Duration = Duration::from_millis(500);

pub struct Copy {
    pub path: PathBuf,
}

pub fn arguments_of(name: &str) -> [String; 4] {
    [
        "--exact".to_owned(),
        format!("on_windows::other_programs::{name}"),
        "--ignored".to_owned(),
        "--nocapture".to_owned(),
    ]
}

pub fn program(name: &str) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command.args(arguments_of(name));
    command
}

pub fn invocation_of(name: &str) -> Invocation {
    let own = env::current_exe().unwrap();
    Invocation {
        program: own,
        arguments: arguments_of(name).iter().map(Into::into).collect(),
        ..invocation("", &[])
    }
}

impl Copy {
    fn at(folder: &Path, name: &str) -> Self {
        let owner = folder.file_name().unwrap().to_string_lossy();
        Self {
            path: folder.join(format!("{owner}-{name}.exe")),
        }
    }

    pub fn of_this_program(room: &Room, name: &str) -> Self {
        let copy = Self::at(room.path(), name);
        fs::copy(env::current_exe().unwrap(), &copy.path).unwrap();
        copy
    }

    pub fn line_that_starts_it(&self, way: &str) -> String {
        let arguments = arguments_of("stays").join(" ");
        format!("start \"\" {way} \"{}\" {arguments}\r", self.path.display())
    }

    pub fn was_started(&self) -> bool {
        self.path.with_extension("started").exists()
    }

    pub fn runs(&self) -> bool {
        let name = self.path.file_name().unwrap().to_string_lossy();
        let told = Command::new("tasklist")
            .args(["/fi", &format!("imagename eq {name}"), "/fo", "csv", "/nh"])
            .output()
            .unwrap();
        assert!(told.status.success());
        String::from_utf8_lossy(&told.stdout).contains(name.as_ref())
    }

    pub fn end(&self) {
        let ended = Command::new("taskkill")
            .args(["/f", "/im"])
            .arg(self.path.file_name().unwrap())
            .output()
            .unwrap();
        assert!(ended.status.success(), "{ended:?}");
        wait_until(|| !self.runs());
    }
}

pub fn last_words() -> Vec<u8> {
    (0..=u8::MAX).cycle().take(BYTES_BEFORE_THE_END).collect()
}

pub fn send_all(endpoint: &mut Endpoint, bytes: &[u8]) {
    let mut rest = bytes;
    while !rest.is_empty() {
        let count = endpoint.send(rest).unwrap();
        rest = &rest[count..];
    }
}

#[test]
#[ignore = "another test starts it"]
fn sends_its_last_words() {
    let place = PathBuf::from(env::var_os(FILE).unwrap());
    let mut leaves = Endpoint::connect(&place).unwrap();
    send_all(&mut leaves, &last_words());
    leaves.close_once_it_has_sent(Instant::now() + LONGEST_FAREWELL);
}

#[test]
#[ignore = "another test starts it"]
fn stays() {
    let started = env::current_exe().unwrap().with_extension("started");
    fs::write(started, process::id().to_string()).unwrap();
    thread::sleep(LIFE_OF_A_PROGRAM_THAT_STAYS);
}

#[test]
#[ignore = "another test starts it"]
fn starts_a_copy_apart() {
    let copy = PathBuf::from(env::var_os(FILE).unwrap());
    let words = arguments_of("stays");
    start_apart(&copy, &words.each_ref().map(AsRef::as_ref)).unwrap();
}

#[test]
#[ignore = "another test starts it"]
fn keeps_its_words() {
    let kept = env::current_exe().unwrap().with_extension("words");
    let words: Vec<String> = env::args().collect();
    fs::write(kept, words.join("\n")).unwrap();
}

#[test]
#[ignore = "another test starts it"]
fn holds_a_console_with_two_programs() {
    let folder = PathBuf::from(env::var_os(FOLDER).unwrap());
    let mut console = Console::start(&invocation("cmd.exe", &[]));
    for (name, way) in [("inside", "/b"), ("apart", "/min")] {
        let line = Copy::at(&folder, name).line_that_starts_it(way);
        console.write(line.as_bytes());
    }
    thread::sleep(LIFE_OF_A_PROGRAM_THAT_STAYS);
}

#[test]
#[ignore = "another test starts it"]
fn copies_its_lines() {
    let mut file = fs::File::create(env::var_os(FILE).unwrap()).unwrap();
    println!("reads-its-lines");
    for line in io::stdin().lock().lines().take(LINES) {
        writeln!(file, "{}", line.unwrap().trim_end()).unwrap();
    }
}

#[test]
#[ignore = "another test starts it"]
fn tells_when_it_is_told_to_end() {
    let told = Wakes::when_this_program_is_told_to_end().unwrap();
    println!("waits-for-the-word");
    assert!(becomes_readable(&told));
    println!("was-told-to-end");
}

#[test]
#[ignore = "another test starts it"]
fn ends_a_ping_by_control_and_c() {
    let mut console = Console::start(&invocation("ping.exe", &["-4", "-t", "localhost"]));
    console.until("127.0.0.1");
    console.write(b"\x03");
    console.end();
}

#[test]
#[ignore = "another test starts it"]
fn sends_back_what_it_gets() {
    let (mut reads, mut writes) = take_the_standard_ends().unwrap();
    let mut buffer = [0; 64];
    loop {
        assert!(becomes_readable(&reads));
        match reads.receive(&mut buffer).unwrap() {
            Received::Bytes(count) => {
                assert_eq!(writes.send(&buffer[..count]).unwrap(), count);
            }
            Received::NothingYet => {}
            Received::TheEnd => break,
        }
    }
    thread::sleep(TIME_TO_WRITE_THE_LAST);
}

#[test]
#[ignore = "another test starts it"]
fn ends_with_its_input() {
    let mut input = StandardInput::of_this_program().unwrap();
    let mut rounds = 0;
    while !input.has_ended_once_it_is_ready() {
        assert!(becomes_readable(&input));
        rounds += 1;
    }
    println!("ended-after-{rounds}-rounds");
}
