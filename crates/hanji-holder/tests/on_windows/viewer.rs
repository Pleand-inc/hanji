#![cfg(test)]

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use hanji_protocol::answer::Outcome;
use hanji_protocol::first::FirstMessage;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{RequestNumber, Room, Size, TerminalNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::row::{Cell, Row};
use hanji_protocol::screen::Screen;
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{End, State, Terminal};
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{FromViewer, Show, Shown, Taken};
use hanji_system::{Endpoint, Interests, Received, Waiting};

const LONGEST_WAIT: Duration = Duration::from_secs(60);
const BYTES_READ_AT_ONCE: usize = 4_096;

pub const fn room(columns: u16, rows: u16) -> Room {
    Room {
        size: Size { columns, rows },
        width_of_a_cell: 8,
        height_of_a_cell: 16,
    }
}

pub struct Viewer {
    endpoint: Endpoint,
    waiting: Waiting,
    came: Vec<u8>,
    pub tabs: Option<Vec<Tab>>,
    pub terminals_and_distributions: Vec<(Terminal, Option<String>)>,
    screens: BTreeMap<TerminalNumber, Screen>,
    outcomes: BTreeMap<RequestNumber, Outcome>,
    requests: u64,
}

pub fn text_of(cells: &[Cell]) -> String {
    cells
        .iter()
        .filter_map(|cell| match cell {
            Cell::Empty => Some(' '),
            Cell::OneCell(character) | Cell::FirstOfTwo(character) => Some(*character),
            Cell::SecondOfTwo => None,
        })
        .collect()
}

fn line_of(row: &Row) -> String {
    let texts = row.stretches.iter().map(|stretch| text_of(&stretch.cells));
    texts.collect::<String>().trim_end().to_owned()
}

impl Viewer {
    pub fn attached_at(place: &Path) -> Self {
        Self::that_speaks(place, SPOKEN)
    }

    pub fn that_speaks(place: &Path, versions: Versions) -> Self {
        let mut viewer = Self {
            endpoint: Endpoint::connect(place).unwrap(),
            waiting: Waiting::new().unwrap(),
            came: Vec::new(),
            tabs: None,
            terminals_and_distributions: Vec::new(),
            screens: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            requests: 0,
        };
        let first = FirstMessage {
            versions,
            purpose: Purpose::Attach,
            version_of_the_program: "0.0.1".to_owned(),
        };
        viewer.send_bytes(&first.to_bytes().unwrap());
        let Some(FromHolder::FirstAnswer(answer)) = viewer.next_message(LONGEST_WAIT) else {
            panic!("the holder sent another message before its first answer");
        };
        assert_eq!(answer.agreed_version, versions.highest);
        viewer.until("the tabs", |viewer| viewer.tabs.is_some());
        viewer
    }

    fn send_bytes(&mut self, bytes: &[u8]) {
        let mut rest = bytes;
        while !rest.is_empty() {
            let mut interests = Interests::default();
            interests.wait_to_write(&self.endpoint);
            let ready = self
                .waiting
                .until_one_is_ready(&interests, Some(LONGEST_WAIT));
            assert!(ready.unwrap().writes(&self.endpoint));
            let count = self.endpoint.send(rest).unwrap();
            rest = &rest[count..];
        }
    }

    pub fn send(&mut self, message: &FromViewer) {
        self.send_bytes(&message.to_bytes().unwrap());
    }

    fn next_message(&mut self, longest: Duration) -> Option<FromHolder> {
        let begun = Instant::now();
        let mut bytes = [0; BYTES_READ_AT_ONCE];
        loop {
            if let Some((message, rest)) = message_at_the_start(&self.came).unwrap() {
                let said = FromHolder::read(message).unwrap();
                self.came = rest.to_vec();
                return Some(said);
            }
            let mut interests = Interests::default();
            interests.wait_to_read(&self.endpoint);
            let left = longest.checked_sub(begun.elapsed())?;
            let ready = self.waiting.until_one_is_ready(&interests, Some(left));
            if !ready.unwrap().reads(&self.endpoint) {
                return None;
            }
            match self.endpoint.receive(&mut bytes).unwrap() {
                Received::Bytes(count) => self.came.extend(&bytes[..count]),
                Received::NothingYet => {}
                Received::TheEnd => panic!("the holder left: {}", self.text_of_each_screen()),
            }
        }
    }

    fn takes_a_screen(&mut self, mut screen: Screen) {
        let terminal = screen.terminal;
        let taken = FromViewer::Taken(Taken {
            terminal,
            sequence: screen.sequence,
        });
        let is_whole = !screen.more_follows;
        if let Some(mut before) = self.screens.remove(&terminal) {
            before.rows.retain(|row| {
                row.place < screen.size.rows
                    && screen.rows.iter().all(|changed| changed.place != row.place)
            });
            screen.rows.append(&mut before.rows);
        }
        screen.rows.sort_by_key(|row| row.place);
        self.screens.insert(terminal, screen);
        if is_whole {
            self.send(&taken);
        }
    }

    fn takes(&mut self, message: FromHolder) {
        match message {
            FromHolder::Tabs(tabs) => self.tabs = Some(tabs),
            FromHolder::Terminal(terminal) => {
                self.terminals_and_distributions.push((terminal, None));
            }
            FromHolder::TerminalInADistribution(told) => {
                let distribution = Some(told.distribution);
                self.terminals_and_distributions
                    .push((told.terminal, distribution));
            }
            FromHolder::Screen(screen) => self.takes_a_screen(screen),
            FromHolder::Answer(answer) => {
                self.outcomes.insert(answer.request, answer.outcome);
            }
            FromHolder::FirstAnswer(_)
            | FromHolder::History(_)
            | FromHolder::Records(_)
            | FromHolder::Bell(_)
            | FromHolder::Clipboard(_) => {}
            FromHolder::InputRefused(refused) => panic!("{refused:?}"),
            FromHolder::SizeRefused(refused) => panic!("{refused:?}"),
            FromHolder::Closing(closing) => panic!("{closing:?}"),
        }
    }

    pub fn until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        let begun = Instant::now();
        while !is_so(self) {
            let left = LONGEST_WAIT.saturating_sub(begun.elapsed());
            let Some(message) = self.next_message(left) else {
                panic!("waited for {what}: {}", self.text_of_each_screen());
            };
            self.takes(message);
        }
    }

    pub fn ask(&mut self, make: impl FnOnce(RequestNumber) -> FromViewer) -> Outcome {
        self.requests += 1;
        let request = RequestNumber(self.requests);
        self.send(&make(request));
        self.until("an answer", |viewer| viewer.outcomes.contains_key(&request));
        self.outcomes[&request].clone()
    }

    pub fn shows(&mut self, terminal: TerminalNumber) {
        let shown = Shown {
            terminal,
            room: room(80, 24),
            since: None,
        };
        let outcome = self.ask(|request| {
            FromViewer::Show(Show {
                request,
                terminals: vec![shown],
            })
        });
        assert_eq!(outcome, Outcome::Accepted);
    }

    pub fn screen(&self, terminal: TerminalNumber) -> Option<&Screen> {
        self.screens.get(&terminal)
    }

    pub fn lines(&self, terminal: TerminalNumber) -> Vec<String> {
        self.screen(terminal).map_or_default(|screen| {
            let rows = screen.rows.iter().map(|changed| &changed.row);
            rows.map(line_of).collect()
        })
    }

    pub fn text(&self, terminal: TerminalNumber) -> String {
        self.lines(terminal).join("\n")
    }

    fn text_of_each_screen(&self) -> String {
        let terminals = self.screens.keys();
        let texts = terminals.map(|terminal| self.text(*terminal));
        texts.collect::<Vec<_>>().join("\n")
    }

    pub fn until_it_shows(&mut self, terminal: TerminalNumber, text: &str) {
        self.until(text, |viewer| viewer.text(terminal).contains(text));
    }

    pub fn has_the_line(&self, terminal: TerminalNumber, line: &str) -> bool {
        self.lines(terminal).iter().any(|held| held == line)
    }

    pub fn until_it_has_the_line(&mut self, terminal: TerminalNumber, line: &str) {
        self.until(line, |viewer| viewer.has_the_line(terminal, line));
    }

    pub fn told_of(&self, terminal: TerminalNumber) -> Option<&Terminal> {
        let mut latest_first = self.terminals_and_distributions.iter().rev();
        let (told, _) = latest_first.find(|(told, _)| told.number == terminal)?;
        Some(told)
    }

    pub fn end(&self, terminal: TerminalNumber) -> Option<End> {
        let State::Ended(end) = self.told_of(terminal)?.state else {
            return None;
        };
        Some(end)
    }

    pub fn until_it_ended(&mut self, terminal: TerminalNumber) -> End {
        self.until("the end of the program", |viewer| {
            viewer.end(terminal).is_some()
        });
        self.end(terminal).unwrap()
    }
}
