#![cfg(test)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::world_with_others::WorldWithOthers;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const PATIENCE: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_millis(1);
const MOST_COMMANDS_OF_A_TEST: u32 = 100;

pub struct RunningCommand {
    program: Child,
    lines: PathBuf,
    problems: PathBuf,
}

#[derive(PartialEq, Eq, Debug)]
pub struct Ended {
    pub status: Option<i32>,
    pub lines: Vec<String>,
    pub problems: String,
}

impl Ended {
    pub fn without_its_end(problem: &str) -> Self {
        Self {
            status: Some(1),
            lines: Vec::new(),
            problems: format!("{problem}\n"),
        }
    }

    pub fn after_saying(lines: &[&str]) -> Self {
        Self {
            status: Some(0),
            lines: lines.iter().map(ToString::to_string).collect(),
            problems: String::new(),
        }
    }
}

fn place_for_the_outputs(folder: &Path) -> PathBuf {
    let place = (0..MOST_COMMANDS_OF_A_TEST)
        .map(|number| folder.with_file_name(format!("command-{number}")))
        .find(|place| !place.exists())
        .unwrap();
    fs::create_dir(&place).unwrap();
    place
}

fn text_in(file: &Path) -> String {
    fs::read_to_string(file).unwrap()
}

impl RunningCommand {
    pub fn in_the_folder(folder: &Path, words: &[&str]) -> Self {
        let outputs = place_for_the_outputs(folder);
        let (lines, problems) = (outputs.join("lines"), outputs.join("problems"));
        let program = Command::new(PROGRAM)
            .arg("device")
            .args(words)
            .arg("--folder")
            .arg(folder)
            .stdin(Stdio::null())
            .stdout(File::create(&lines).unwrap())
            .stderr(File::create(&problems).unwrap())
            .spawn()
            .unwrap();
        Self {
            program,
            lines,
            problems,
        }
    }

    pub fn begin(others: &WorldWithOthers, words: &[&str]) -> Self {
        Self::in_the_folder(&others.world.folder.join("h"), words)
    }

    pub fn lines(&self) -> Vec<String> {
        text_in(&self.lines).lines().map(str::to_owned).collect()
    }

    pub fn says(&self, text: &str) -> bool {
        self.lines().iter().any(|line| line == text)
    }

    pub fn is_ended(&mut self) -> bool {
        self.program.try_wait().unwrap().is_some()
    }

    fn told(mut self) -> Ended {
        let status = self.program.wait().unwrap().code();
        Ended {
            status,
            lines: self.lines(),
            problems: text_in(&self.problems),
        }
    }

    pub fn ends_alone(mut self) -> Ended {
        let began = Instant::now();
        while !self.is_ended() {
            assert!(began.elapsed() < PATIENCE, "{:?}", self.lines());
            sleep(PAUSE);
        }
        self.told()
    }

    pub fn ends(mut self, others: &mut WorldWithOthers) -> Ended {
        let began = Instant::now();
        while !self.is_ended() {
            assert!(began.elapsed() < PATIENCE, "{:?}", self.lines());
            others.steps(1);
        }
        others.steps(3);
        self.told()
    }

    pub fn gets_killed(mut self, others: &mut WorldWithOthers) {
        self.program.kill().unwrap();
        self.program.wait().unwrap();
        others.steps(5);
    }
}

pub fn run(others: &mut WorldWithOthers, words: &[&str]) -> Ended {
    RunningCommand::begin(others, words).ends(others)
}
