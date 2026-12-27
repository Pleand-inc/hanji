#![cfg(test)]

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::serving::socket_for_viewers_in;

use crate::room::Room;
use crate::window::Window;

pub const APP: &str = "hanji-app.exe";
pub const HOLDER: &str = "hanji-holder.exe";
pub const PATIENCE: Duration = Duration::from_secs(60);
const PAUSE: Duration = Duration::from_millis(20);
const RUNS_CMD: &str = "set new-tab-command cmd.exe";

pub struct Stage {
    pub room: Room,
    pub programs: PathBuf,
    pub folder: PathBuf,
    pub environment: Vec<(&'static str, OsString)>,
}

pub fn wait_until(what: &str, mut is_so: impl FnMut() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "waited for {what}");
        thread::sleep(PAUSE);
    }
}

pub fn holder_that_was_built() -> PathBuf {
    let holder = Path::new(env!("CARGO_BIN_EXE_hanji-app")).with_file_name(HOLDER);
    assert!(holder.is_file(), "build hanji-holder before these tests");
    holder
}

pub fn put_the_programs_into(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hanji-app"), folder.join(APP)).unwrap();
    fs::copy(holder_that_was_built(), folder.join(HOLDER)).unwrap();
}

impl Stage {
    pub fn named(name: &str) -> Self {
        let room = Room::for_the_test(&format!("app-{name}"));
        let programs = room.at("programs");
        put_the_programs_into(&programs);
        let stage = Self {
            programs,
            folder: room.at("held"),
            environment: vec![
                ("LOCALAPPDATA", room.at("local").into()),
                ("APPDATA", room.at("roaming").into()),
            ],
            room,
        };
        stage.configures("hanjirc", RUNS_CMD);
        stage
    }

    pub fn configures(&self, file: &str, text: &str) {
        let folder = self.room.at("roaming").join("hanji");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(file), text).unwrap();
    }

    pub fn app_in(&self, programs: &Path) -> Command {
        let mut app = Command::new(programs.join(APP));
        app.envs(self.environment.iter().cloned());
        app
    }

    pub fn opens_a_window(&self) -> Window {
        self.opens_a_window_with_the_app_in(&self.programs)
    }

    pub fn opens_a_window_with_the_app_in(&self, programs: &Path) -> Window {
        let mut app = self.app_in(programs);
        app.arg("--folder").arg(&self.folder);
        Window::opened_by(app)
    }

    pub fn file_of_the_pipe(&self) -> PathBuf {
        socket_for_viewers_in(&self.folder)
    }

    fn line_of_the_pipe(&self, line: usize) -> Option<String> {
        let text = fs::read_to_string(self.file_of_the_pipe()).ok()?;
        text.lines().nth(line).map(str::to_owned)
    }

    pub fn name_of_the_pipe(&self) -> String {
        self.line_of_the_pipe(0).unwrap()
    }

    pub fn holder(&self) -> String {
        self.line_of_the_pipe(1).unwrap()
    }

    pub fn program_of_the_holder(&self) -> PathBuf {
        let asked = format!("(Get-Process -Id {}).Path", self.holder());
        let told = Command::new("powershell")
            .args(["-NoProfile", "-Command", &asked])
            .output()
            .unwrap();
        let path = String::from_utf8(told.stdout).unwrap();
        fs::canonicalize(path.trim()).unwrap()
    }

    pub fn ends_the_holder(&self) {
        let Some(number) = self.line_of_the_pipe(1) else {
            return;
        };
        Command::new("taskkill")
            .args(["/f", "/fi", &format!("pid eq {number}")])
            .args(["/fi", &format!("imagename eq {HOLDER}")])
            .output()
            .unwrap();
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        self.ends_the_holder();
        let begun = Instant::now();
        while fs::remove_dir_all(self.room.path()).is_err() && begun.elapsed() < PATIENCE {
            thread::sleep(PAUSE);
        }
        fs::create_dir_all(self.room.path()).unwrap_or_default();
    }
}
