#![cfg(test)]

use std::env::consts::EXE_SUFFIX;
use std::env::temp_dir;
use std::fs;
use std::io::{Read, Write};
use std::iter;
use std::path::PathBuf;
use std::process::{self, Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use hanji_app::menus::MenuItem;

use crate::home_of_a_program::give_the_home;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const LONGEST_TIME_TO_END: Duration = Duration::from_secs(1);
const STATE_OF_THE_WINDOW: [u8; 21] = [
    21, 0, 0, 0, 1, 0, 0, 0x48, 0x44, 0, 0, 0x16, 0x44, 0, 0, 0, 0x40, 1, 1, 0, 0,
];
const DOUBLE_CLICK: [u8; 4] = [0xF4, 1, 0, 0];
const KIND_OF_THE_FONTS: u8 = 2;
const KIND_OF_A_CHOICE: u8 = 9;
const ORDER_TO_MINIMISE: [u8; 2] = [12, 3];
const ORDER_TO_END: [u8; 1] = [13];

struct Started {
    program: Child,
    home: PathBuf,
}

impl Started {
    fn with_a_window(name: &str) -> (Self, ChildStdin, ChildStdout) {
        Self::with_the_arguments(name, &[])
    }

    fn with_the_arguments(name: &str, arguments: &[&str]) -> (Self, ChildStdin, ChildStdout) {
        let home = temp_dir().join(format!("hanji-app-program-{name}-{}", process::id()));
        fs::create_dir_all(&home).unwrap();
        let program_without_a_holder = home.join(format!("hanji-app{EXE_SUFFIX}"));
        fs::copy(PROGRAM, &program_without_a_holder).unwrap();
        let mut command = Command::new(program_without_a_holder);
        give_the_home(&mut command, &home);
        let program = command
            .arg("--folder")
            .arg(home.join("holder"))
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut started = Self { program, home };
        let mut input = started.program.stdin.take().unwrap();
        let mut output = started.program.stdout.take().unwrap();
        input.write_all(&STATE_OF_THE_WINDOW).unwrap();
        input.write_all(&DOUBLE_CLICK).unwrap();
        while next_message(&mut output)[0] != KIND_OF_THE_FONTS {}
        (started, input, output)
    }

    fn end_within_the_time(&mut self) -> Option<ExitStatus> {
        let began = Instant::now();
        while began.elapsed() < LONGEST_TIME_TO_END {
            if let Some(status) = self.program.try_wait().unwrap() {
                return Some(status);
            }
            sleep(Duration::from_millis(10));
        }
        None
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        self.program.kill().unwrap_or_default();
        self.program.wait().map_or_default(drop);
        fs::remove_dir_all(&self.home).unwrap_or_default();
    }
}

fn next_message(output: &mut ChildStdout) -> Vec<u8> {
    let mut length = [0; 4];
    output.read_exact(&mut length).unwrap();
    let mut message = vec![0; usize::try_from(u32::from_le_bytes(length)).unwrap()];
    output.read_exact(&mut message).unwrap();
    message
}

#[test]
fn the_program_answers_the_state_of_the_window_with_its_fonts() {
    let (mut started, input, output) = Started::with_a_window("fonts");
    drop(input);
    drop(output);
    assert!(started.end_within_the_time().is_some());
}

#[test]
fn the_program_ends_within_a_second_after_its_input_ended() {
    let (mut started, input, _output) = Started::with_a_window("end");
    drop(input);
    assert!(started.end_within_the_time().unwrap().success());
}

#[test]
fn the_window_of_the_quick_terminal_is_told_by_the_argument() {
    for (name, arguments, is_minimised) in [
        ("main", &[][..], true),
        ("quick", &["--quick-terminal"][..], false),
        (
            "quick-default",
            &["--quick-terminal", "--default-configuration"][..],
            false,
        ),
    ] {
        let (_started, mut input, mut output) = Started::with_the_arguments(name, arguments);
        for item in [MenuItem::MinimiseTheWindow, MenuItem::Quit] {
            input.write_all(&[5, 0, 0, 0, KIND_OF_A_CHOICE]).unwrap();
            input.write_all(&item.number().to_le_bytes()).unwrap();
        }

        let told: Vec<Vec<u8>> = iter::repeat_with(|| next_message(&mut output))
            .take_while(|message| *message != ORDER_TO_END)
            .collect();

        let has_told = told.iter().any(|message| *message == ORDER_TO_MINIMISE);
        assert_eq!(has_told, is_minimised, "{name}");
    }
}

#[test]
fn the_program_ends_with_a_failure_at_a_message_that_it_cannot_read() {
    let (mut started, mut input, _output) = Started::with_a_window("failure");
    input.write_all(&[1, 0, 0, 0, 99]).unwrap();
    assert!(!started.end_within_the_time().unwrap().success());
}

#[test]
fn the_version_names_the_program_and_its_build() {
    let output = Command::new(PROGRAM).arg("--version").output().unwrap();
    let line = String::from_utf8(output.stdout).unwrap();
    let words: Vec<&str> = line.split_whitespace().collect();
    assert_eq!(words[..2], ["hanji-app", env!("CARGO_PKG_VERSION")]);
    assert_eq!(words.len(), 3);
}

#[test]
fn the_tools_know_the_default_configuration() {
    let output = Command::new(PROGRAM).arg("names").output().unwrap();
    assert!(output.status.success());
    assert_ne!(output.stdout, b"");
}

#[test]
fn an_unknown_argument_and_a_folder_without_its_name_are_refused() {
    for argument in ["--unknown", "--folder"] {
        let output = Command::new(PROGRAM).arg(argument).output().unwrap();
        assert!(!output.status.success());
        assert_eq!(output.stdout, b"");
    }
}
