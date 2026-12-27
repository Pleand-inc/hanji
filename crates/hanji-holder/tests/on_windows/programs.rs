#![cfg(test)]

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use crate::room::Room;

pub const FILE: &str = "HANJI_FILE_OF_THE_TEST";
pub const LINES: usize = 20_000;
pub const READS_ITS_LINES: &str = "reads-its-lines";
const LIFE_OF_A_PROGRAM_THAT_STAYS: Duration = Duration::from_mins(2);
const LIFE_OF_A_PROGRAM_THAT_PRINTS: Duration = Duration::from_secs(40);

pub struct Copy {
    path: PathBuf,
}

pub fn arguments_of(name: &str) -> [String; 4] {
    [
        "--exact".to_owned(),
        format!("programs::{name}"),
        "--ignored".to_owned(),
        "--nocapture".to_owned(),
    ]
}

pub fn command_interpreter() -> PathBuf {
    Path::new(r"C:\Windows\System32\cmd.exe").to_owned()
}

impl Copy {
    pub fn of(program: &Path, room: &Room, name: &str) -> Self {
        let owner = room.path().file_name().unwrap().to_string_lossy();
        let path = room.at(&format!("{owner}-{name}.exe"));
        fs::copy(program, &path).unwrap();
        Self { path }
    }

    pub fn of_this_program(room: &Room, name: &str) -> Self {
        Self::of(&env::current_exe().unwrap(), room, name)
    }

    pub fn path(&self) -> &str {
        self.path.to_str().unwrap()
    }

    fn line_that_starts(&self, way: &str, test: &str) -> String {
        let arguments = arguments_of(test).join(" ");
        format!("start \"\" {way} \"{}\" {arguments}\r", self.path())
    }

    pub fn line_that_starts_it(&self, way: &str) -> String {
        self.line_that_starts(way, "stays")
    }

    pub fn line_that_makes_it_print_in_the_console(&self) -> String {
        self.line_that_starts("/b", "prints_without_end")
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
}

#[test]
#[ignore = "another test starts it"]
fn stays() {
    let started = env::current_exe().unwrap().with_extension("started");
    fs::write(started, "").unwrap();
    thread::sleep(LIFE_OF_A_PROGRAM_THAT_STAYS);
}

#[test]
#[ignore = "another test starts it"]
fn prints_without_end() {
    let started = env::current_exe().unwrap().with_extension("started");
    fs::write(started, "").unwrap();
    let begun = Instant::now();
    while begun.elapsed() < LIFE_OF_A_PROGRAM_THAT_PRINTS {
        println!("a line of a program that prints without end");
    }
}

#[test]
#[ignore = "another test starts it"]
fn copies_its_lines() {
    let mut file = fs::File::create(env::var_os(FILE).unwrap()).unwrap();
    println!("{READS_ITS_LINES}");
    for line in io::stdin().lock().lines().take(LINES) {
        writeln!(file, "{}", line.unwrap().trim_end()).unwrap();
    }
}
