#![cfg(test)]

use std::env::temp_dir;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::{Incoming, framed};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::terminal::{BlockedBy, State, Status, StatusRecord, Terminal};

use crate::holder_of_a_test::{HolderOfATest, terminal};
use crate::world::{CHOSEN_FOLDER, World, tabs};

const PATIENCE: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_millis(5);

const WINDOW: u8 = 1;
const DRAWN: u8 = 11;
const METRICS: u8 = 12;

pub const PICTURE: u8 = 1;
const FONTS: u8 = 2;
const MENUS: u8 = 5;
const ELEMENTS: u8 = 6;

pub struct AppOnAnEnglishSystem {
    program: Child,
    input: ChildStdin,
    messages: Receiver<Vec<u8>>,
    pub heard: Vec<Vec<u8>>,
    pub holder: HolderOfATest,
    home: PathBuf,
}

impl Drop for AppOnAnEnglishSystem {
    fn drop(&mut self) {
        self.program.kill().unwrap_or_default();
        self.program.wait().unwrap();
        fs::remove_dir_all(&self.home).unwrap_or_default();
    }
}

fn messages_of(mut output: ChildStdout) -> Receiver<Vec<u8>> {
    let (teller, messages) = channel();
    spawn(move || {
        let mut incoming = Incoming::default();
        let mut bytes = vec![0; 65_536];
        while let Ok(count @ 1..) = output.read(&mut bytes) {
            incoming.add(&bytes[..count]);
            while let Some(message) = incoming.message().unwrap() {
                teller.send(message).unwrap_or_default();
            }
        }
    });
    messages
}

fn bytes_of_the_window() -> Vec<u8> {
    let lengths = [800.0_f32, 600.0, 2.0].map(f32::to_le_bytes).concat();
    let active_visible_still_and_light = [1, 1, 0, 0];
    let double_click = 500_u32.to_le_bytes();
    [
        lengths.as_slice(),
        &active_visible_still_and_light,
        &double_click,
    ]
    .concat()
}

fn bytes_of_the_metrics(number: [u8; 4]) -> Vec<u8> {
    let cell = [8.0_f32, 16.0].map(f32::to_le_bytes).concat();
    let cell_in_pixels = [16_u16, 32].map(u16::to_le_bytes).concat();
    let lines = [1.25_f32, 1.25].map(f32::to_le_bytes).concat();
    let no_families = [0, 0];
    [
        number.as_slice(),
        &cell,
        &cell_in_pixels,
        &lines,
        &no_families,
    ]
    .concat()
}

pub fn holds(message: &[u8], text: &str) -> bool {
    let bytes = text.as_bytes();
    message.windows(bytes.len()).any(|part| part == bytes)
}

impl AppOnAnEnglishSystem {
    fn in_the_home(name: &str) -> Self {
        let home = temp_dir().join(format!("he-{name}-{}", process::id()));
        let of_hanji = home.join(".config/hanji");
        fs::create_dir_all(&of_hanji).unwrap();
        fs::write(of_hanji.join("settings.scm"), CHOSEN_FOLDER).unwrap();
        Self::started_from(Path::new(env!("CARGO_BIN_EXE_hanji-app")), home)
    }

    pub fn started_from(program: &Path, home: PathBuf) -> Self {
        let folder = home.join("holder");
        let mut holder = HolderOfATest::with(tabs(1));
        holder.begin(&folder.join("holder.sock"));
        let mut program = Command::new(program)
            .arg("--folder")
            .arg(&folder)
            .env("HOME", &home)
            .env("LANG", "en_US.UTF-8")
            .env("LC_ALL", "en_US.UTF-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = program.stdin.take().unwrap();
        let messages = messages_of(program.stdout.take().unwrap());
        let mut app = Self {
            program,
            input,
            messages,
            heard: Vec::new(),
            holder,
            home,
        };
        app.tell(WINDOW, &bytes_of_the_window());
        app
    }

    pub fn tell(&mut self, kind: u8, body: &[u8]) {
        let message = framed(kind, body).unwrap();
        self.input.write_all(&message).unwrap();
    }

    fn answer(&mut self, message: &[u8]) {
        let Some((kind, body)) = message.split_first() else {
            return;
        };
        let Some(number) = body.first_chunk::<4>() else {
            return;
        };
        match *kind {
            PICTURE => self.tell(DRAWN, &[number.as_slice(), &[1]].concat()),
            FONTS => self.tell(METRICS, &bytes_of_the_metrics(*number)),
            _ => {}
        }
    }

    pub fn last(&self, kind: u8) -> Option<&Vec<u8>> {
        let mut heard = self.heard.iter().rev();
        heard.find(|message| message.first() == Some(&kind))
    }

    pub fn wait_until_the_last(&mut self, kind: u8, texts: &[&str]) {
        let began = Instant::now();
        while !self
            .last(kind)
            .is_some_and(|message| texts.iter().all(|text| holds(message, text)))
        {
            assert!(began.elapsed() < PATIENCE, "waited for {texts:?}");
            self.turn();
        }
    }

    pub fn turn(&mut self) {
        self.holder.advance();
        while let Ok(message) = self.messages.try_recv() {
            self.answer(&message);
            self.heard.push(message);
        }
        sleep(PAUSE);
    }

    pub fn how_it_ended(&mut self) -> Option<ExitStatus> {
        self.program.try_wait().unwrap()
    }
}

#[test]
fn an_agent_that_waits_for_a_permission_is_told_in_korean() {
    let mut app = AppOnAnEnglishSystem::in_the_home("row");
    app.wait_until_the_last(PICTURE, &["탭 1"]);
    let asks_for_a_permission = StatusRecord {
        status: Status::Blocked,
        kind: Some(BlockedBy::Permission),
        ..World::record()
    };
    app.holder.set_the_terminal(Terminal {
        records: vec![asks_for_a_permission],
        ..terminal(10, State::Running)
    });
    app.wait_until_the_last(PICTURE, &["탭 1", "◆"]);
    app.wait_until_the_last(ELEMENTS, &["탭 1, 허락 필요"]);
}

#[test]
fn a_window_without_a_tab_and_its_menus_are_in_korean() {
    let mut app = AppOnAnEnglishSystem::in_the_home("window");
    app.wait_until_the_last(PICTURE, &["탭 1"]);
    app.holder.tabs = Vec::new();
    app.holder.tell(&FromHolder::Tabs(Vec::new()));
    app.wait_until_the_last(PICTURE, &["열린 탭이 없어요", "새 탭"]);
    app.wait_until_the_last(MENUS, &["기본 설정 사용"]);
}
