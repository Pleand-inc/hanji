#![cfg(test)]

use std::env;
use std::fs::{self, File};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use winsafe::{HWND, POINT, SIZE};

use super::picture::Picture;
use super::tab::Tab;
use crate::keyboard::{ENTER, SHIFT, strike, strike_with};
use crate::stage::{
    APP, HOLDER, PATIENCE, Stage, answer_of_powershell, program_that_was_built, wait_until,
};
use crate::windows_of_a_process::visible_windows_of;

const HANJI: &str = "hanji.exe";
const FILE_OF_THE_ONE_KEYBOARD: &str = "hanji-keyboard-of-the-tests";
const WIDTH_THAT_THE_SCREEN_HOLDS: i32 = 1_000;
const HEIGHT_THAT_THE_SCREEN_HOLDS: i32 = 680;
const PAUSE_BETWEEN_TWO_PICTURES: Duration = Duration::from_millis(200);

const ROWS_OF_THE_KEYBOARD: [(u16, &str, &str); 5] = [
    (0x02, "1234567890-=", "!@#$%^&*()_+"),
    (0x10, "qwertyuiop[]", "QWERTYUIOP{}"),
    (0x1E, "asdfghjkl;'`", "ASDFGHJKL:\"~"),
    (0x2B, "\\zxcvbnm,./", "|ZXCVBNM<>?"),
    (0x39, " ", ""),
];

pub struct Person {
    pub stage: Stage,
    hanji: Option<u32>,
    keyboard: File,
}

fn key_of(letter: char) -> (u16, bool) {
    for (first, plain, with_shift) in ROWS_OF_THE_KEYBOARD {
        for (letters, is_with_shift) in [(plain, false), (with_shift, true)] {
            let place = (first..).zip(letters.chars());
            for (scan_code, held) in place {
                if held == letter {
                    return (scan_code, is_with_shift);
                }
            }
        }
    }
    panic!("no key gives {letter}");
}

fn taskkill(words: &[&str]) -> bool {
    let told = Command::new("taskkill").args(words).output();
    told.is_ok_and(|told| told.status.success())
}

fn process_and_title_of_what_is_in_front() -> Option<(u32, String)> {
    let window = HWND::GetForegroundWindow()?;
    let (_, process) = window.GetWindowThreadProcessId();
    Some((process, window.GetWindowText().unwrap_or_default()))
}

impl Person {
    pub fn at_the_keyboard(name: &str) -> Self {
        let keyboard = File::create(env::temp_dir().join(FILE_OF_THE_ONE_KEYBOARD)).unwrap();
        keyboard.lock().unwrap();
        let stage = Stage::named(name);
        fs::copy(program_that_was_built(HANJI), stage.programs.join(HANJI)).unwrap();
        Self {
            stage,
            hanji: None,
            keyboard,
        }
    }

    fn starts_hanji_as_the_explorer_does(&self) -> u32 {
        let program = self.stage.programs.join(HANJI);
        let file = self.stage.room.at("process-of-hanji");
        let start = format!(
            "(Start-Process -PassThru -FilePath '{}' -ArgumentList '--folder', '\"{}\"').Id \
             | Set-Content -Encoding Ascii '{}'",
            program.display(),
            self.stage.folder.display(),
            file.display()
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &start])
            .envs(self.stage.environment.iter().cloned())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        fs::read_to_string(file).unwrap().trim().parse().unwrap()
    }

    pub fn opens_hanji(&mut self) -> Tab {
        let process = self.starts_hanji_as_the_explorer_does();
        self.hanji = Some(process);
        wait_until("a window of hanji.exe on the screen", || {
            !visible_windows_of(process).is_empty()
        });
        self.gives_the_window(WIDTH_THAT_THE_SCREEN_HOLDS, HEIGHT_THAT_THE_SCREEN_HOLDS);
        self.brings_the_window_to_the_front();
        Tab::of(&self.stage)
    }

    fn window(&self) -> HWND {
        let mut windows = visible_windows_of(self.hanji.unwrap());
        windows.pop().unwrap()
    }

    pub fn gives_the_window(&self, width: i32, height: i32) {
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let corner = POINT::default();
        self.window().MoveWindow(corner, size, true).unwrap();
    }

    fn is_at_the_window(&self) -> bool {
        let in_front = process_and_title_of_what_is_in_front();
        in_front.map(|(process, _)| process) == self.hanji
    }

    fn brings_the_window_to_the_front(&self) {
        let process = self.hanji.unwrap();
        let activation = format!("(New-Object -ComObject WScript.Shell).AppActivate({process})");
        wait_until("the window of hanji.exe in front", || {
            answer_of_powershell(&activation);
            self.is_at_the_window()
        });
    }

    pub fn strikes(&self, keys: impl FnOnce()) {
        assert!(
            self.is_at_the_window(),
            "the keys would go to {:?}",
            process_and_title_of_what_is_in_front()
        );
        keys();
    }

    pub fn types(&self, text: &str) {
        self.strikes(|| {
            for letter in text.chars() {
                match key_of(letter) {
                    (scan_code, true) => strike_with(SHIFT, scan_code),
                    (scan_code, false) => strike(scan_code),
                }
            }
        });
    }

    pub fn types_the_line(&self, line: &str) {
        self.types(line);
        self.strikes(|| strike(ENTER));
    }

    pub fn until_the_window_shows(&self, what: &str, is_so: impl Fn(&Picture) -> bool) {
        let file = self.stage.room.at("picture.bmp");
        let begun = Instant::now();
        loop {
            let window = self.window();
            let inside = window.GetClientRect().unwrap();
            let picture = Picture::of(window.ClientToScreenRc(inside).unwrap(), &file);
            if is_so(&picture) {
                return;
            }
            assert!(
                begun.elapsed() < PATIENCE,
                "waited for {what} in the window, whose colours are {:?}",
                picture.most_used_colors()
            );
            thread::sleep(PAUSE_BETWEEN_TWO_PICTURES);
        }
    }

    pub fn programs_that_run(&self) -> Vec<(String, u32)> {
        let own = fs::canonicalize(&self.stage.programs).unwrap();
        let told = answer_of_powershell(
            "Get-CimInstance Win32_Process -Filter \"Name LIKE 'hanji%'\" \
             | ForEach-Object { \"$($_.ProcessId) $($_.ExecutablePath)\" }",
        );
        let mut programs: Vec<(String, u32)> = told
            .lines()
            .filter_map(|line| {
                let (process, path) = line.split_once(' ')?;
                let path = fs::canonicalize(path).ok()?;
                let name = path.file_name()?.to_str()?.to_owned();
                let is_own = path.parent() == Some(own.as_path());
                is_own.then(|| (name, process.parse().unwrap()))
            })
            .collect();
        programs.sort();
        programs
    }

    fn waits_until_only_the_holder_runs(&mut self) {
        wait_until("the end of hanji.exe and of hanji-app.exe", || {
            let programs = self.programs_that_run();
            programs.iter().all(|(name, _)| name == HOLDER)
        });
        self.hanji = None;
    }

    pub fn closes_the_window(&mut self) {
        let process = self.hanji.unwrap().to_string();
        assert!(taskkill(&["/pid", &process]));
        self.waits_until_only_the_holder_runs();
    }

    pub fn ends_the_app_from_outside(&mut self) {
        let programs = self.programs_that_run();
        let app = programs.iter().find(|(name, _)| name == APP).unwrap();
        assert!(taskkill(&["/f", "/pid", &app.1.to_string()]));
        self.waits_until_only_the_holder_runs();
    }
}

impl Drop for Person {
    fn drop(&mut self) {
        if let Some(process) = self.hanji {
            taskkill(&["/f", "/pid", &process.to_string()]);
        }
        self.keyboard.unlock().unwrap_or_default();
    }
}
