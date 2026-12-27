#![cfg(test)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{Item, Picture};
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::{
    Answer, Appearance, Key, KeyPhase, Letters, Metrics, Modifier, Modifiers, WindowState,
};
use hanji_window::orders::order_in;
use hanji_window::said::Said;

use crate::stage::PATIENCE;

const LONGEST_TIME_TO_END: Duration = Duration::from_secs(1);
const PAUSE: Duration = Duration::from_millis(5);
const BYTES_READ_AT_ONCE: usize = 65_536;
const CODE_OF_ENTER: u16 = 0x24;

pub struct Window {
    app: Child,
    input: Option<ChildStdin>,
    orders: Receiver<Order>,
    lines: Vec<String>,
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

fn lines_of(picture: &Picture) -> Vec<String> {
    let mut rows: BTreeMap<u32, BTreeMap<u16, &str>> = BTreeMap::new();
    for item in &picture.items {
        if let Item::Cells {
            point, clusters, ..
        } = item
        {
            let row = rows.entry(point.y.to_bits()).or_default();
            row.extend(clusters.each().map(|((column, _), text)| (column, text)));
        }
    }
    rows.into_values()
        .map(|row| row.into_values().collect())
        .collect()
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
        };
        window.say(&Said::Window(state()));
        window
    }

    fn say(&mut self, said: &Said) {
        let input = self.input.as_mut().unwrap();
        input.write_all(&said.message().unwrap()).unwrap();
    }

    fn follow(&mut self, order: Order) {
        if let Order::UseFonts(fonts) = &order {
            self.say(&Said::Metrics(metrics(fonts.number)));
        }
        if let Order::Draw { number, picture } = order {
            self.lines = lines_of(&picture);
            self.say(&Said::Drawn(Answer {
                number,
                is_done: true,
            }));
        }
    }

    fn until(&mut self, what: &str, is_so: impl Fn(&[String]) -> bool) {
        let begun = Instant::now();
        while !is_so(&self.lines) {
            let left = PATIENCE.saturating_sub(begun.elapsed());
            match self.orders.recv_timeout(left) {
                Ok(order) => self.follow(order),
                Err(cause) => panic!("waited for {what} ({cause}): {:#?}", self.lines),
            }
        }
    }

    pub fn until_it_shows_the_line(&mut self, line: &str) {
        self.until(line, |lines| lines.iter().any(|held| held == line));
    }

    pub fn until_it_shows_a_prompt(&mut self) {
        self.until("a prompt", |lines| {
            lines.last().is_some_and(|line| line.ends_with('>'))
        });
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
        self.say(&Said::Text(line.to_owned()));
        self.strikes((CODE_OF_ENTER, "\r"), &[]);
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
