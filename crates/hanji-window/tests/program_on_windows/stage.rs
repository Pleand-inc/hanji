#![cfg(test)]

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::order::{OpeningOfTheWindow, Order};
use hanji_configuration::pipe::told::{Told, WindowState};

use super::windows_of_a_process::visible_windows_from_the_front;

pub const ARGUMENTS: [&str; 2] = ["--folder", "a-folder-of-the-test"];
const LONGEST_WAIT: Duration = Duration::from_secs(30);
const PAUSE: Duration = Duration::from_millis(10);

pub struct Stage {
    pub folder: PathBuf,
    pub hanji: Child,
}

fn app_of_a_test() -> PathBuf {
    let programs = Path::new(env!("CARGO_BIN_EXE_hanji")).parent().unwrap();
    programs.join("examples").join("app_of_a_test.exe")
}

pub fn command_of(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.args(ARGUMENTS);
    command
}

fn path_that_begins_with(folder: &Path) -> OsString {
    let others = env::var_os("PATH").unwrap_or_default();
    let folders = [folder.to_owned()]
        .into_iter()
        .chain(env::split_paths(&others));
    env::join_paths(folders).unwrap()
}

pub fn wait_until(mut is_so: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < LONGEST_WAIT {
        if is_so() {
            return true;
        }
        thread::sleep(PAUSE);
    }
    false
}

pub fn told_to_the_app_in(folder: &Path) -> Vec<Told> {
    let mut incoming = Incoming::default();
    incoming.add(&fs::read(folder.join("told")).unwrap_or_default());
    let mut told = Vec::new();
    while let Some(message) = incoming.message().unwrap() {
        told.push(Told::read(&message).unwrap());
    }
    told
}

impl Stage {
    pub fn open(name: &str) -> Self {
        Self::open_with_the_app_in(name, "programs")
    }

    pub fn open_with_the_app_in(name: &str, folder_of_the_app: &str) -> Self {
        Self::open_by((name, folder_of_the_app), command_of)
    }

    pub fn open_by(place: (&str, &str), command_for: impl FnOnce(&Path) -> Command) -> Self {
        let opening = Order::OpenTheWindow(OpeningOfTheWindow {
            fills_its_screen: false,
        });
        Self::start_by(place, &[opening], command_for)
    }

    pub fn start_by(
        (name, folder_of_the_app): (&str, &str),
        orders: &[Order],
        command_for: impl FnOnce(&Path) -> Command,
    ) -> Self {
        let orders: Vec<Vec<u8>> = orders
            .iter()
            .map(|order| order.message().unwrap())
            .collect();
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("hanji-window-{}-{name}", process::id()));
        let programs = folder.join("programs");
        let elsewhere = folder.join("elsewhere");
        fs::create_dir_all(&programs).unwrap();
        fs::create_dir_all(&elsewhere).unwrap();
        fs::write(folder.join("orders"), orders.concat()).unwrap();
        let program = programs.join("hanji.exe");
        fs::copy(env!("CARGO_BIN_EXE_hanji"), &program).unwrap();
        fs::copy(
            app_of_a_test(),
            folder.join(folder_of_the_app).join("hanji-app.exe"),
        )
        .unwrap();
        let hanji = command_for(&program)
            .env("HANJI_FOLDER_OF_THE_TEST", &folder)
            .env("PATH", path_that_begins_with(&elsewhere))
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        Self { folder, hanji }
    }

    pub fn told(&self) -> Vec<Told> {
        told_to_the_app_in(&self.folder)
    }

    pub fn last_told<Found>(&self, awaited: impl Fn(Told) -> Option<Found>) -> Found {
        let mut found = None;
        wait_until(|| {
            found = self.told().into_iter().rev().find_map(&awaited);
            found.is_some()
        });
        found.unwrap_or_else(|| panic!("told only {:?}", self.told()))
    }

    pub fn last_state(&self, is_awaited: impl Fn(WindowState) -> bool) -> WindowState {
        self.last_told(|told| {
            let Told::Window(state) = told else {
                return None;
            };
            is_awaited(state).then_some(state)
        })
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if thread::panicking() {
            eprintln!(
                "the visible windows from the front: {:#?}",
                visible_windows_from_the_front()
            );
        }
        self.hanji.kill().unwrap_or_default();
        self.hanji.wait().map_or_default(drop);
        wait_until(|| fs::remove_dir_all(&self.folder).is_ok());
    }
}
