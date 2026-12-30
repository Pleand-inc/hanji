#![cfg(test)]

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::serving::{socket_for_acts_in, socket_for_viewers_in};
use hanji_protocol::versions::Versions;

use crate::room::Room;
use crate::viewer::Viewer;

pub const PATIENCE: Duration = Duration::from_secs(60);
const PAUSE: Duration = Duration::from_millis(20);
const HOLDER: &str = env!("CARGO_BIN_EXE_hanji-holder");
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct RunningHolder {
    process: Child,
}

pub struct World {
    holder: Option<RunningHolder>,
    pub room: Room,
    pub folder: PathBuf,
    names_its_folder: bool,
    environment: Vec<(OsString, OsString)>,
    lacking: Vec<OsString>,
    program: PathBuf,
}

pub fn wait_until(what: &str, longest: Duration, is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < longest, "waited for {what}");
        thread::sleep(PAUSE);
    }
}

fn holder_with(program: &Path, words: &[&OsStr]) -> Command {
    let mut command = Command::new(program);
    command
        .args(words)
        .arg("--ends-with-its-input")
        .creation_flags(CREATE_NO_WINDOW);
    command
}

pub fn one_more_holder_for(folder: &OsStr) -> Output {
    holder_with(HOLDER.as_ref(), &["--folder".as_ref(), folder])
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

impl RunningHolder {
    fn wait_for_the_end(&mut self) -> ExitStatus {
        let begun = Instant::now();
        loop {
            if let Some(status) = self.process.try_wait().unwrap() {
                return status;
            }
            assert!(begun.elapsed() < PATIENCE, "the holder did not end");
            thread::sleep(PAUSE);
        }
    }
}

impl Drop for RunningHolder {
    fn drop(&mut self) {
        self.process.kill().unwrap_or_default();
        self.process.wait().unwrap();
    }
}

fn name_in(file: &Path) -> String {
    let text = fs::read_to_string(file).unwrap();
    text.lines().next().unwrap().to_owned()
}

impl World {
    pub fn planned(name: &str) -> Self {
        let room = Room::for_the_test(name);
        Self {
            holder: None,
            folder: room.at("held"),
            room,
            names_its_folder: true,
            environment: Vec::new(),
            lacking: Vec::new(),
            program: HOLDER.into(),
        }
    }

    pub fn named(name: &str) -> Self {
        let mut world = Self::planned(name);
        world.start();
        world
    }

    pub fn whose_holder_stands_with((name, beside): (&str, &[&str])) -> Self {
        let mut world = Self::planned(name);
        let folder = world.room.at("of-the-holder");
        fs::create_dir(&folder).unwrap();
        world.program = folder.join("hanji-holder.exe");
        fs::copy(HOLDER, &world.program).unwrap();
        for file in beside {
            let built = Path::new(HOLDER).with_file_name(file);
            fs::copy(built, folder.join(file)).unwrap();
        }
        world.start();
        world
    }

    pub fn in_the_folder_of_the_user(name: &str) -> Self {
        let mut world = Self::planned(name);
        world.folder = world.room.at("hanji");
        world.names_its_folder = false;
        world.has_its_local_data_in(world.room.path().to_owned());
        world.start();
        world
    }

    pub fn has_its_local_data_in(&mut self, folder: PathBuf) {
        self.has("LOCALAPPDATA", folder);
    }

    pub fn has(&mut self, variable: &str, value: impl Into<OsString>) {
        self.environment.push((variable.into(), value.into()));
    }

    pub fn lacks(&mut self, variable: &str) {
        self.lacking.push(variable.into());
    }

    pub fn whose_path_is_one_folder(name: &str, put_into: impl FnOnce(&Path)) -> Self {
        let mut world = Self::planned(name);
        let folder = world.room.at("the-path");
        fs::create_dir(&folder).unwrap();
        put_into(&folder);
        world.has("PATH", folder);
        world
    }

    pub fn with_a_folder_of_its_path(name: &str, put_into: impl FnOnce(&Path)) -> Self {
        let mut world = Self::planned(name);
        let folder = world.room.at("in-the-path");
        fs::create_dir(&folder).unwrap();
        put_into(&folder);
        let before = env::var_os("PATH").unwrap();
        let folders = env::split_paths(&before).chain([folder]);
        world.has("PATH", env::join_paths(folders).unwrap());
        world.start();
        world
    }

    pub fn start(&mut self) {
        let words: &[&OsStr] = if self.names_its_folder {
            &["--folder".as_ref(), self.folder.as_ref()]
        } else {
            &[]
        };
        let mut holder = holder_with(&self.program, words);
        for variable in &self.lacking {
            holder.env_remove(variable);
        }
        let process = holder
            .envs(self.environment.clone())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let number = process.id().to_string();
        self.holder = Some(RunningHolder { process });
        wait_until("a holder that listens", PATIENCE, || {
            fs::read_to_string(self.file_of_the_pipe())
                .is_ok_and(|text| text.lines().nth(1) == Some(number.as_str()))
        });
    }

    pub fn number_of_the_holder(&self) -> u32 {
        self.holder.as_ref().unwrap().process.id()
    }

    fn file_of_the_pipe(&self) -> PathBuf {
        socket_for_viewers_in(&self.folder)
    }

    pub fn name_of_the_pipe(&self) -> String {
        name_in(&self.file_of_the_pipe())
    }

    pub fn file_of_the_pipe_for_acts(&self) -> PathBuf {
        socket_for_acts_in(&self.folder)
    }

    pub fn name_of_the_pipe_for_acts(&self) -> String {
        name_in(&self.file_of_the_pipe_for_acts())
    }

    pub fn viewer(&self) -> Viewer {
        Viewer::attached_at(&self.file_of_the_pipe())
    }

    pub fn viewer_that_speaks_alone(&self, version: u16) -> Viewer {
        let alone = Versions {
            lowest: version,
            highest: version,
        };
        Viewer::that_speaks(&self.file_of_the_pipe(), alone)
    }

    pub fn end(&mut self) -> ExitStatus {
        let mut holder = self.holder.take().unwrap();
        drop(holder.process.stdin.take());
        holder.wait_for_the_end()
    }

    pub fn kill(&mut self) {
        self.holder = None;
    }
}
