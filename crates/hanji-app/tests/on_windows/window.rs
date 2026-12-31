#![cfg(test)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::iter::repeat_n;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::order::{Act, Menu, MenuLine, Order};
use hanji_configuration::pipe::picture::{Item, Picture};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::{
    Answer, Appearance, Button, Clipboard, Key, KeyPhase, Letters, Metrics, Modifier, Modifiers,
    Mouse, MousePhase, WindowState,
};
use hanji_window::orders::order_in;
use hanji_window::said::Said;

use crate::stage::PATIENCE;

const LONGEST_TIME_TO_END: Duration = Duration::from_secs(1);
const PAUSE: Duration = Duration::from_millis(5);
const BYTES_READ_AT_ONCE: usize = 65_536;
const PARTS_OF_A_CODE: usize = 3;
const DIGITS_IN_A_PART: usize = 4;

pub const ENTER: (u16, &str) = (0x24, "\r");

pub struct Window {
    app: Child,
    input: Option<ChildStdin>,
    orders: Receiver<Order>,
    lines: Vec<String>,
    labels: Vec<String>,
    places_of_the_labels: Vec<Area>,
    menus: Vec<Menu>,
    pub acts: Vec<Act>,
    milliseconds: u64,
    question_about_the_clipboard: Option<u32>,
    written_to_the_clipboard: Option<String>,
}

fn hear(mut app: impl Read, orders: &Sender<Order>) {
    let mut incoming = Incoming::default();
    let mut bytes = vec![0; BYTES_READ_AT_ONCE];
    loop {
        let count = app.read(&mut bytes).unwrap_or_default();
        if count == 0 {
            return;
        }
        incoming.add(&bytes[..count]);
        while let Some(message) = incoming.message().unwrap() {
            orders.send(order_in(&message).unwrap()).unwrap_or_default();
        }
    }
}

fn state() -> WindowState {
    WindowState {
        size: Size {
            width: 1_200.0,
            height: 800.0,
        },
        scale: 1.0,
        is_active: true,
        is_visible: true,
        is_moving: false,
        appearance: Appearance::Dark,
        milliseconds_of_a_double_click: 500,
    }
}

fn metrics(number: u32) -> Metrics {
    Metrics {
        number,
        cell: Size {
            width: 8.0,
            height: 16.0,
        },
        width_in_pixels: 8,
        height_in_pixels: 16,
        line_of_macos: 1.25,
        line_of_the_terminal: 1.25,
        families_in_use: vec!["Consolas".to_owned()],
    }
}

fn line_with_its_blanks(row: &BTreeMap<u16, (u8, &str)>) -> String {
    let mut line = String::new();
    let mut end = 0;
    for (column, (cells, text)) in row {
        let blanks = column.saturating_sub(end);
        line.extend(repeat_n(' ', usize::from(blanks)));
        line.push_str(text);
        end = column + u16::from(*cells);
    }
    line
}

fn lines_of(picture: &Picture) -> Vec<String> {
    let mut rows: BTreeMap<u32, BTreeMap<u16, (u8, &str)>> = BTreeMap::new();
    for item in &picture.items {
        if let Item::Cells {
            point, clusters, ..
        } = item
        {
            let row = rows.entry(point.y.to_bits()).or_default();
            let placed = clusters.each();
            row.extend(placed.map(|((column, cells), text)| (column, (cells, text))));
        }
    }
    rows.values().map(line_with_its_blanks).collect()
}

fn labels_of(picture: &Picture) -> (Vec<String>, Vec<Area>) {
    let items = picture.items.iter();
    items
        .filter_map(|item| {
            if let Item::Label { text, area, .. } = item {
                Some((text.clone(), *area))
            } else {
                None
            }
        })
        .unzip()
}

fn is_a_code(label: &str) -> bool {
    let parts: Vec<&str> = label.split(' ').collect();
    parts.len() == PARTS_OF_A_CODE
        && parts
            .iter()
            .all(|part| part.len() == DIGITS_IN_A_PART && part.parse::<u16>().is_ok())
}

impl Window {
    pub fn opened_by(mut app: Command) -> Self {
        let mut app = app
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let output = app.stdout.take().unwrap();
        let (sender, orders) = channel();
        thread::spawn(move || hear(output, &sender));
        let mut window = Self {
            input: app.stdin.take(),
            app,
            orders,
            lines: Vec::new(),
            labels: Vec::new(),
            places_of_the_labels: Vec::new(),
            menus: Vec::new(),
            acts: Vec::new(),
            milliseconds: 0,
            question_about_the_clipboard: None,
            written_to_the_clipboard: None,
        };
        window.say(&Said::Window(state()));
        window
    }

    fn say(&mut self, said: &Said) {
        let message = said.message().unwrap();
        self.input.as_mut().unwrap().write_all(&message).unwrap();
    }

    fn follow(&mut self, order: Order) {
        if let Order::UseFonts(fonts) = &order {
            self.say(&Said::Metrics(metrics(fonts.number)));
        }
        if let Order::ReadTheClipboard { question, .. } = &order {
            self.question_about_the_clipboard = Some(*question);
        }
        if let Order::WriteTheClipboard { number, text } = &order {
            self.written_to_the_clipboard = Some(text.clone());
            self.say(&Said::ClipboardWritten(Answer {
                number: *number,
                is_done: true,
            }));
        }
        if let Order::Act(act) = order {
            self.acts.push(act);
        }
        if let Order::ShowMenus(menus) = &order {
            self.menus.clone_from(menus);
        }
        if let Order::Draw { number, picture } = order {
            self.lines = lines_of(&picture);
            (self.labels, self.places_of_the_labels) = labels_of(&picture);
            self.say(&Said::Drawn(Answer {
                number,
                is_done: true,
            }));
        }
    }

    fn until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        let begun = Instant::now();
        while !is_so(self) {
            let left = PATIENCE.saturating_sub(begun.elapsed());
            match self.orders.recv_timeout(left) {
                Ok(order) => self.follow(order),
                Err(cause) => panic!(
                    "waited for {what} ({cause}): {:#?} {:#?}",
                    self.lines, self.labels
                ),
            }
        }
    }

    pub fn until_it_shows_the_line(&mut self, line: &str) {
        self.until(line, |window| window.lines.iter().any(|held| held == line));
    }

    pub fn until_it_shows_the_label(&mut self, label: &str) {
        self.until(label, |window| {
            window.labels.iter().any(|held| held == label)
        });
    }

    pub fn until_it_shows_a_label_with(&mut self, part: &str) {
        self.until(part, |window| {
            window.labels.iter().any(|held| held.contains(part))
        });
    }

    pub fn until_the_lines_of_a_notice_say(&mut self, part: &str) {
        self.until(part, |window| window.labels.join(" ").contains(part));
    }

    pub fn until_no_label_has(&mut self, part: &str) {
        self.until(&format!("the end of {part}"), |window| {
            window.labels.iter().all(|held| !held.contains(part))
        });
    }

    pub fn until_it_shows_a_code(&mut self) -> String {
        self.until("a code", |window| {
            window.labels.iter().any(|label| is_a_code(label))
        });
        let mut labels = self.labels.iter();
        labels.find(|label| is_a_code(label)).unwrap().clone()
    }

    pub fn until_it_writes_the_clipboard(&mut self) -> String {
        self.until("a text for the clipboard", |window| {
            window.written_to_the_clipboard.is_some()
        });
        self.written_to_the_clipboard.take().unwrap()
    }

    pub fn chooses_in_the_menus(&mut self, title: &str) {
        let lines = self.menus.iter().flat_map(|menu| &menu.lines);
        let number = lines
            .filter_map(|line| match line {
                MenuLine::Entry(entry) => Some(entry),
                MenuLine::Separator => None,
            })
            .find(|entry| entry.title == title)
            .unwrap()
            .number;
        self.say(&Said::ChosenInTheMenus(number));
    }

    pub fn presses_the_label(&mut self, label: &str) {
        self.until_it_shows_the_label(label);
        let place = self.labels.iter().position(|held| held == label).unwrap();
        let area = self.places_of_the_labels[place];
        let point = Point {
            x: area.x + area.width / 2.0,
            y: area.y + area.height / 2.0,
        };
        self.milliseconds += 1_000;
        for phase in [MousePhase::Press, MousePhase::Release] {
            self.say(&Said::Mouse(Mouse {
                phase,
                button: Button::Left,
                clicks: 1,
                modifiers: Modifiers::default(),
                point,
                milliseconds: self.milliseconds,
            }));
        }
    }

    pub fn until_the_prompt_holds(&mut self, typed: &str) {
        self.until(typed, |window| {
            let prompt = window.lines.last().and_then(|line| line.split_once('>'));
            prompt.is_some_and(|(_, held)| held == typed)
        });
    }

    pub fn until_it_shows_a_prompt(&mut self) {
        self.until_the_prompt_holds("");
    }

    pub fn until_it_is_asked_for_the_clipboard(&mut self) {
        self.until("the order to read the clipboard", |window| {
            window.question_about_the_clipboard.is_some()
        });
    }

    pub fn answers_that_the_clipboard_holds(&mut self, holds: &Clipboard) {
        let question = self.question_about_the_clipboard.take().unwrap();
        self.say(&Said::Clipboard {
            question,
            holds: holds.clone(),
        });
    }

    pub fn types(&mut self, text: &str) {
        self.say(&Said::Text(text.to_owned()));
    }

    pub fn strikes(&mut self, (code, letter): (u16, &str), held: &[Modifier]) {
        let press = Key {
            phase: KeyPhase::Press,
            code,
            modifiers: Modifiers::of(held),
            text: String::new(),
            letters: Letters {
                given: letter.to_owned(),
                without_modifiers: letter.to_owned(),
                with_shift: String::new(),
                with_command: letter.to_owned(),
            },
        };
        let release = Key {
            phase: KeyPhase::Release,
            ..press.clone()
        };
        self.say(&Said::Key(press));
        self.say(&Said::Key(release));
    }

    pub fn types_the_line(&mut self, line: &str) {
        self.types(line);
        self.strikes(ENTER, &[]);
    }

    pub fn closes(&mut self) -> Option<ExitStatus> {
        self.input = None;
        let begun = Instant::now();
        while begun.elapsed() < LONGEST_TIME_TO_END {
            if let Some(status) = self.app.try_wait().unwrap() {
                return Some(status);
            }
            thread::sleep(PAUSE);
        }
        None
    }

    pub fn loses_its_app(&mut self) {
        self.app.kill().unwrap();
        self.app.wait().unwrap();
    }

    pub fn hears_the_end_within_the_time(&self) -> bool {
        let begun = Instant::now();
        loop {
            let left = LONGEST_TIME_TO_END.saturating_sub(begun.elapsed());
            match self.orders.recv_timeout(left) {
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => return true,
                Err(RecvTimeoutError::Timeout) => return false,
            }
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.app.kill().unwrap_or_default();
        self.app.wait().map_or_default(drop);
    }
}
