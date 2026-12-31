#![cfg(test)]

use std::env::temp_dir;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use hanji_app::device_command::{Called, carry_out};
use hanji_app::holder::wire::Wire;
use hanji_app::others::door::{Door, place_for_commands_in};
use hanji_protocol::command::{DeviceCommand, ToCommand, WayToJoin};

const PATIENCE: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_millis(1);
const DIGITS: &str = "482173019426";
const ENDED_BEFORE: &str =
    "hanji가 종료돼서 끝까지 하지 못했어요. hanji를 연 뒤 hanji device list로 확인해 주세요\n";

struct Lines(Sender<String>);

impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        self.0.send(text).unwrap();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct RunningCommand {
    lines: Receiver<String>,
    ended: JoinHandle<(u8, String)>,
}

impl RunningCommand {
    fn prints(&self, line: &str) {
        let mut printed = String::new();
        while !printed.ends_with('\n') {
            printed.push_str(&self.lines.recv_timeout(PATIENCE).unwrap());
        }
        assert_eq!(printed, format!("{line}\n"));
    }

    fn ends_with(self, expected: (u8, &str)) {
        let (status, problems) = self.ended.join().unwrap();
        assert_eq!((status, problems.as_str()), expected);
        assert_eq!(self.lines.try_iter().count(), 0);
    }
}

struct App {
    folder: PathBuf,
    door: Door,
}

impl App {
    fn in_a_folder(name: &str) -> Self {
        let folder = temp_dir().join(format!("hanji-app-{name}-{}", process::id()));
        fs::create_dir_all(&folder).unwrap();
        let mut door = Door::in_the_folder(&folder);
        door.open();
        Self { folder, door }
    }

    fn is_asked(&mut self, command: &DeviceCommand) -> (RunningCommand, Wire) {
        let place = place_for_commands_in(&self.folder);
        let asked = command.clone();
        let (tells, lines) = channel();
        let ended = thread::spawn(move || {
            let mut problems = Vec::new();
            let status = carry_out(&asked, &place, (Lines(tells), &mut problems)).unwrap();
            (status, String::from_utf8(problems).unwrap())
        });
        let began = Instant::now();
        loop {
            if let Some((came, wire)) = self.door.advance(Instant::now()).pop() {
                assert_eq!(came, *command);
                return (RunningCommand { lines, ended }, wire);
            }
            assert!(began.elapsed() < PATIENCE);
            thread::sleep(PAUSE);
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.folder).unwrap_or_default();
    }
}

fn tells(wire: &mut Wire, told: &ToCommand) {
    wire.put(&told.to_bytes().unwrap());
    wire.move_what_can_move();
}

#[test]
fn a_command_prints_each_line_as_it_comes_and_ends_with_the_status_that_it_is_told() {
    let mut app = App::in_a_folder("line-by-line");
    let (command, mut wire) = app.is_asked(&DeviceCommand::List);
    for line in ["회사 맥", "다른 기기에서 열기가 꺼져 있어요"] {
        tells(&mut wire, &ToCommand::Line(line.to_owned()));
        command.prints(line);
    }
    tells(
        &mut wire,
        &ToCommand::Problem("코드가 맞지 않아요".to_owned()),
    );
    tells(&mut wire, &ToCommand::End(1));
    app.door.see_off(wire, Instant::now());
    command.ends_with((1, "코드가 맞지 않아요\n"));

    let (command, mut wire) = app.is_asked(&DeviceCommand::TurnOff);
    tells(&mut wire, &ToCommand::End(0));
    app.door.see_off(wire, Instant::now());
    command.ends_with((0, ""));
}

#[test]
fn a_command_whose_app_ends_before_it_says_so() {
    let mut app = App::in_a_folder("ends-before");
    let (command, wire) = app.is_asked(&DeviceCommand::Add);
    drop(wire);
    command.ends_with((1, ENDED_BEFORE));
}

fn called_with(words: &[&str]) -> Called {
    let words: Vec<String> = words.iter().map(ToString::to_string).collect();
    Called::with(&words).unwrap()
}

#[test]
fn a_code_is_taken_with_and_without_its_spaces() {
    let forms: [&[&str]; 3] = [
        &["join", "4821", "7301", "9426"],
        &["join", "4821 7301 9426"],
        &["join", DIGITS],
    ];
    for form in forms {
        let expected = DeviceCommand::Join(DIGITS.to_owned(), WayToJoin::default());
        assert_eq!(called_with(form).command, expected, "{form:?}");
    }
}

#[test]
fn each_option_is_read_before_and_after_the_words_of_its_command() {
    let closed = WayToJoin {
        stays_closed: true,
        is_of_an_organization: false,
    };
    let of_an_organization = WayToJoin {
        stays_closed: false,
        is_of_an_organization: true,
    };
    for (option, way) in [("--closed", closed), ("--organization", of_an_organization)] {
        let expected = DeviceCommand::Join(DIGITS.to_owned(), way);
        for words in [["join", option, DIGITS], ["join", DIGITS, option]] {
            assert_eq!(called_with(&words).command, expected, "{words:?}");
        }
    }
    let list = Called {
        command: DeviceCommand::List,
        folder: Some(PathBuf::from("held")),
    };
    for words in [["--folder", "held", "list"], ["list", "--folder", "held"]] {
        assert_eq!(called_with(&words), list, "{words:?}");
    }
    assert_eq!(called_with(&["list"]).folder, None);
}
