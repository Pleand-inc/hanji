#![cfg(test)]

use std::env;
use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::told::Button;
use winsafe::{HWND, POINT, SIZE, SetCursorPos};

use super::picture::Picture;
use super::places::{Cells, Point, is_the_shown_tab};
use super::tab::Tab;
use crate::buttons::{press, release};
use crate::keyboard::{ALT, CONTROL, ENTER, HeldDown, SHIFT, strike_with};
use crate::stage::{
    APP, HANJI, HOLDER, PATIENCE, Stage, answer_of_powershell, program_that_was_built, wait_until,
};
use crate::strokes::strike;
use crate::windows_of_a_process::{visible_windows_from_the_front, visible_windows_of};

pub const CMD: &[u16] = &[CONTROL, SHIFT];
pub const CMD_AND_SHIFT: &[u16] = &[CONTROL, SHIFT, ALT];
const T: u16 = 0x14;
const KEY_AFTER_WHICH_WINDOWS_LETS_A_WINDOW_COME_IN_FRONT: u16 = ALT;

const FILE_OF_THE_ONE_KEYBOARD: &str = "hanji-keyboard-of-the-tests";
const WIDTH_THAT_THE_SCREEN_HOLDS: i32 = 1_000;
const HEIGHT_THAT_THE_SCREEN_HOLDS: i32 = 680;
const PAUSE_BETWEEN_TWO_PICTURES: Duration = Duration::from_millis(200);
const PAUSE_IN_A_DRAG: Duration = Duration::from_millis(50);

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
    window: Option<HWND>,
    keyboard: File,
}

pub struct HeldButton;

impl HeldButton {
    fn from_now_on() -> Self {
        press(Button::Left);
        Self
    }
}

impl Drop for HeldButton {
    fn drop(&mut self) {
        release(Button::Left);
    }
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

fn is_in_front(process: u32) -> bool {
    process_and_title_of_what_is_in_front().is_some_and(|(in_front, _)| in_front == process)
}

pub fn bring_to_the_front(process: u32) {
    let activation = format!("(New-Object -ComObject WScript.Shell).AppActivate({process})");
    let begun = Instant::now();
    answer_of_powershell(&activation);
    while !is_in_front(process) {
        assert!(
            begun.elapsed() < PATIENCE,
            "{process} does not come in front of {:?}",
            process_and_title_of_what_is_in_front()
        );
        strike(KEY_AFTER_WHICH_WINDOWS_LETS_A_WINDOW_COME_IN_FRONT);
        answer_of_powershell(&activation);
    }
}

impl Person {
    pub fn at_the_keyboard(name: &str) -> Self {
        let stage = Stage::named(name);
        fs::copy(program_that_was_built(HANJI), stage.programs.join(HANJI)).unwrap();
        Self::on(stage)
    }

    pub fn on(stage: Stage) -> Self {
        let keyboard = File::create(env::temp_dir().join(FILE_OF_THE_ONE_KEYBOARD)).unwrap();
        keyboard.lock().unwrap();
        Self {
            stage,
            hanji: None,
            window: None,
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

    fn starts_hanji_and_sees_its_window(&mut self) -> u32 {
        let process = self.starts_hanji_as_the_explorer_does();
        self.hanji = Some(process);
        wait_until("a window of hanji.exe on the screen", || {
            self.window = visible_windows_of(process).pop();
            self.window.is_some()
        });
        process
    }

    pub fn starts_hanji_and_sees_whether_it_is_maximised(&mut self) -> bool {
        self.starts_hanji_and_sees_its_window();
        self.window().IsZoomed()
    }

    pub fn opens_hanji(&mut self) -> Tab {
        let process = self.starts_hanji_and_sees_its_window();
        self.gives_the_window(WIDTH_THAT_THE_SCREEN_HOLDS, HEIGHT_THAT_THE_SCREEN_HOLDS);
        bring_to_the_front(process);
        Tab::of(&self.stage)
    }

    pub fn opens_a_tab(&self, place: usize) -> Tab {
        self.strikes_with(CMD, T);
        let mut tab = Tab::at(&self.stage, place);
        tab.until_it_shows_a_prompt();
        self.until_the_shown_tab_is(place);
        tab
    }

    pub fn opens_hanji_with_two_tabs(&mut self) -> [Tab; 2] {
        let mut first = self.opens_hanji();
        first.until_it_shows_a_prompt();
        let second = self.opens_a_tab(1);
        [first, second]
    }

    pub fn until_the_shown_tab_is(&self, place: usize) {
        self.until_the_window_shows("another tab", |picture| is_the_shown_tab(picture, place));
    }

    pub fn process_of_the_window(&self) -> u32 {
        self.hanji.unwrap()
    }

    fn window(&self) -> &HWND {
        self.window.as_ref().unwrap()
    }

    pub fn until_the_window_is_minimised(&self) {
        wait_until("a minimised window", || self.window().IsIconic());
    }

    pub fn gives_the_window(&self, width: i32, height: i32) {
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let corner = POINT::default();
        self.window().MoveWindow(corner, size, true).unwrap();
    }

    pub fn width_and_height_of_the_picture(&self) -> (i32, i32) {
        let picture = self.window().GetClientRect().unwrap();
        (picture.right, picture.bottom)
    }

    pub fn is_at_the_window(&self) -> bool {
        self.hanji.is_some_and(is_in_front)
    }

    pub fn points_at(&self, (x, y): Point) {
        let corner = self.window().ClientToScreen(POINT::default()).unwrap();
        SetCursorPos(corner.x + x, corner.y + y).unwrap();
    }

    pub fn drags_and_holds(&self, from: Point, to: Point) -> HeldButton {
        self.points_at(from);
        let held = HeldButton::from_now_on();
        thread::sleep(PAUSE_IN_A_DRAG);
        self.points_at(to);
        thread::sleep(PAUSE_IN_A_DRAG);
        held
    }

    pub fn drags(&self, from: Point, to: Point) {
        drop(self.drags_and_holds(from, to));
    }

    pub fn strikes(&self, keys: impl FnOnce()) {
        assert!(
            self.is_at_the_window(),
            "the keys would go to {:?}",
            process_and_title_of_what_is_in_front()
        );
        keys();
    }

    pub fn strikes_with(&self, held: &[u16], scan_code: u16) {
        self.strikes_while_holding(held, || strike(scan_code));
    }

    pub fn strikes_while_holding(&self, held: &[u16], keys: impl FnOnce()) {
        self.strikes(|| {
            let held: Vec<HeldDown> = held
                .iter()
                .map(|scan_code| HeldDown::from_now_on(*scan_code))
                .collect();
            keys();
            drop(held);
        });
    }

    pub fn types(&self, text: &str) {
        for letter in text.chars() {
            self.strikes(|| match key_of(letter) {
                (scan_code, true) => strike_with(SHIFT, scan_code),
                (scan_code, false) => strike(scan_code),
            });
        }
    }

    pub fn types_the_line(&self, line: &str) {
        self.types(line);
        self.strikes(|| strike(ENTER));
    }

    pub fn prints_the_line(&self, tab: &mut Tab, line: &str) -> Cells {
        self.types_the_line(&format!("echo {line}"));
        tab.until_it_has_the_line(line);
        tab.until_it_shows_a_prompt();
        self.picture_at_rest();
        tab.cells_of_the_line(line)
    }

    pub fn picture(&self) -> Picture {
        let window = self.window();
        let inside = window.GetClientRect().unwrap();
        let file = self.stage.room.at("picture.bmp");
        Picture::of(window.ClientToScreenRc(inside).unwrap(), &file)
    }

    pub fn picture_at_rest(&self) -> Picture {
        let mut before = self.picture();
        let begun = Instant::now();
        while begun.elapsed() < PATIENCE {
            thread::sleep(PAUSE_BETWEEN_TWO_PICTURES);
            let now = self.picture();
            if now == before {
                return now;
            }
            before = now;
        }
        panic!("the window never came to rest");
    }

    pub fn until_the_window_shows(&self, what: &str, is_so: impl Fn(&Picture) -> bool) {
        let begun = Instant::now();
        loop {
            let picture = self.picture();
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

    pub fn opens_hanji_by_the_entry(&mut self, entry: &Path) -> Tab {
        let start = format!("Start-Process -FilePath '{}'", entry.display());
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &start])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        wait_until("a window of the hanji.exe of the entry", || {
            let mut programs = self.programs_that_run().into_iter();
            self.hanji = programs
                .find(|(name, _)| name == HANJI)
                .map(|(_, process)| process);
            self.window = self
                .hanji
                .and_then(|process| visible_windows_of(process).pop());
            self.window.is_some()
        });
        self.gives_the_window(WIDTH_THAT_THE_SCREEN_HOLDS, HEIGHT_THAT_THE_SCREEN_HOLDS);
        self.comes_back_to_the_window();
        Tab::of(&self.stage)
    }

    pub fn comes_back_to_the_window(&self) {
        bring_to_the_front(self.process_of_the_window());
    }

    pub fn waits_until_only_the_holder_runs(&mut self) {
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
        if thread::panicking() {
            eprintln!(
                "the visible windows from the front: {:#?}",
                visible_windows_from_the_front()
            );
        }
        if let Some(process) = self.hanji {
            taskkill(&["/f", "/pid", &process.to_string()]);
        }
        self.keyboard.unlock().unwrap_or_default();
    }
}
