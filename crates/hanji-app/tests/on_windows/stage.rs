#![cfg(test)]

use std::env;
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
pub const HANJI: &str = "hanji.exe";
pub const HOLDER: &str = "hanji-holder.exe";
pub const ENCLAVE: &str = "hanji-enclave.exe";
pub const FILES_OF_THE_CONSOLE_HOST: [&str; 2] = ["conpty.dll", "OpenConsole.exe"];
pub const PATIENCE: Duration = Duration::from_secs(60);
const PAUSE: Duration = Duration::from_millis(20);
const RUNS_CMD: &str = "set new-tab-command cmd.exe";
const FILE_OF_THE_SETTINGS: &str = "settings.scm";
const COMMAND_INTERPRETER: &str = r"C:\Windows\System32\cmd.exe";
const STOPS_AT_AN_ERROR: &str = "$ErrorActionPreference = 'Stop';";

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

pub fn answer_of_powershell(command: &str) -> String {
    let told = Command::new("powershell")
        .args(["-NoProfile", "-Command", STOPS_AT_AN_ERROR, command])
        .output()
        .unwrap();
    let complaint = String::from_utf8_lossy(&told.stderr);
    assert!(told.status.success(), "{command}: {complaint}");
    String::from_utf8_lossy(&told.stdout).trim().to_owned()
}

pub fn program_that_was_built(name: &str) -> PathBuf {
    let program = Path::new(env!("CARGO_BIN_EXE_hanji-app")).with_file_name(name);
    assert!(program.is_file(), "build {name} before these tests");
    program
}

pub fn file_of_the_console_host_beside_the_programs(name: &str) -> PathBuf {
    let file = Path::new(env!("CARGO_BIN_EXE_hanji-app")).with_file_name(name);
    assert!(
        file.is_file(),
        "put {name} beside the programs before these tests"
    );
    file
}

pub fn put_the_programs_into(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    for name in [APP, HOLDER, ENCLAVE] {
        fs::copy(program_that_was_built(name), folder.join(name)).unwrap();
    }
    for name in FILES_OF_THE_CONSOLE_HOST {
        let file = file_of_the_console_host_beside_the_programs(name);
        fs::copy(file, folder.join(name)).unwrap();
    }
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
        stage.starts_its_tabs_in("~/");
        stage
    }

    pub fn in_the_room(room: Room, programs: PathBuf, folder: PathBuf) -> Self {
        Self {
            room,
            programs,
            folder,
            environment: Vec::new(),
        }
    }

    fn folder_of_the_configuration(&self) -> PathBuf {
        self.room.at("roaming").join("hanji")
    }

    pub fn configures(&self, file: &str, text: &str) {
        let folder = self.folder_of_the_configuration();
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(file), text).unwrap();
    }

    pub fn starts_its_tabs_in(&self, folder: &str) {
        let chosen = format!("(set-options! :new-tab-folder \"{folder}\")");
        self.configures(FILE_OF_THE_SETTINGS, &chosen);
    }

    pub fn has_no_folder_for_its_tabs(&self) {
        let folder = self.folder_of_the_configuration();
        fs::remove_file(folder.join(FILE_OF_THE_SETTINGS)).unwrap();
    }

    pub fn runs_cmd_with_the_lines(&self, lines: &str) {
        self.configures("hanjirc", &format!("{RUNS_CMD}\n{lines}\n"));
    }

    pub fn has_another_holder_on_its_path(&mut self) {
        let folder = self.room.at("of-the-path");
        fs::create_dir(&folder).unwrap();
        fs::copy(self.programs.join(HOLDER), folder.join(HOLDER)).unwrap();
        self.begins_its_path_with(folder);
    }

    pub fn runs_cmd_in_place_of_wsl(&mut self, words: &str) {
        let folder = self.room.at("in-place-of-wsl");
        fs::create_dir(&folder).unwrap();
        fs::copy(COMMAND_INTERPRETER, folder.join("wsl.exe")).unwrap();
        self.begins_its_path_with(folder);
        self.configures("hanjirc", &format!("set new-tab-command wsl.exe {words}"));
    }

    fn begins_its_path_with(&mut self, folder: PathBuf) {
        let before = env::var_os("PATH").unwrap();
        let folders = [folder].into_iter().chain(env::split_paths(&before));
        let path = env::join_paths(folders).unwrap();
        self.environment.push(("PATH", path));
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
        let path = answer_of_powershell(&format!("(Get-Process -Id {}).Path", self.holder()));
        fs::canonicalize(path).unwrap()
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
