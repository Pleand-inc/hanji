#![cfg(test)]

use std::collections::BTreeMap;
use std::path::Path;

use hanji_protocol::answer::Outcome;
use hanji_protocol::first::FirstMessage;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{RequestNumber, Room, Size, TerminalNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::row::{Cell, Row};
use hanji_protocol::screen::Screen;
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, Tab, TabChange};
use hanji_protocol::terminal::{End, State};
use hanji_protocol::versions::SPOKEN;
use hanji_protocol::viewer::{FromViewer, Input, InputSource, NewRoom, Show, Shown, Start, Taken};
use hanji_system::{Endpoint, Interests, Received, Waiting};

use crate::world::PATIENCE;

const BYTES_READ_AT_ONCE: usize = 4_096;
const FOLDER_OF_THE_TABS: &str = r"C:\Windows";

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
    states: BTreeMap<TerminalNumber, State>,
    rows: BTreeMap<TerminalNumber, Vec<String>>,
    outcomes: BTreeMap<RequestNumber, Outcome>,
    requests: u64,
}

fn text_of(row: &Row) -> String {
    row.stretches
        .iter()
        .flat_map(|stretch| &stretch.cells)
        .filter_map(|cell| match cell {
            Cell::Empty => Some(' '),
            Cell::OneCell(character) | Cell::FirstOfTwo(character) => Some(*character),
            Cell::SecondOfTwo => None,
        })
        .collect::<String>()
        .trim_end()
        .to_owned()
}

fn opening(words: &[&str]) -> Opening {
    Opening {
        folder: FOLDER_OF_THE_TABS.to_owned(),
        start: Command {
            program: words[0].to_owned(),
            arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
        },
        resume: None,
        room: room(80, 24),
        only_when_there_is_none: false,
    }
}

impl Viewer {
    pub fn attached_at(place: &Path) -> Self {
        let mut viewer = Self {
            endpoint: Endpoint::connect(place).unwrap(),
            waiting: Waiting::new().unwrap(),
            came: Vec::new(),
            tabs: None,
            states: BTreeMap::new(),
            rows: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            requests: 0,
        };
        let first = FirstMessage {
            versions: SPOKEN,
            purpose: Purpose::Attach,
            version_of_the_program: "0.0.1".to_owned(),
        };
        viewer.send_bytes(&first.to_bytes().unwrap());
        viewer.until(|viewer| viewer.tabs.is_some());
        viewer
    }

    fn send_bytes(&mut self, bytes: &[u8]) {
        let mut rest = bytes;
        while !rest.is_empty() {
            let mut interests = Interests::default();
            interests.wait_to_write(&self.endpoint);
            let ready = self.waiting.until_one_is_ready(&interests, Some(PATIENCE));
            assert!(ready.unwrap().writes(&self.endpoint));
            let count = self.endpoint.send(rest).unwrap();
            rest = &rest[count..];
        }
    }

    fn send(&mut self, message: &FromViewer) {
        self.send_bytes(&message.to_bytes().unwrap());
    }

    fn next_message(&mut self) -> FromHolder {
        let mut bytes = [0; BYTES_READ_AT_ONCE];
        loop {
            if let Some((message, rest)) = message_at_the_start(&self.came).unwrap() {
                let said = FromHolder::read(message).unwrap();
                self.came = rest.to_vec();
                return said;
            }
            let mut interests = Interests::default();
            interests.wait_to_read(&self.endpoint);
            let ready = self.waiting.until_one_is_ready(&interests, Some(PATIENCE));
            assert!(ready.unwrap().reads(&self.endpoint), "{:?}", self.rows);
            match self.endpoint.receive(&mut bytes).unwrap() {
                Received::Bytes(count) => self.came.extend(&bytes[..count]),
                Received::NothingYet => {}
                Received::TheEnd => panic!("the holder left: {:?}", self.rows),
            }
        }
    }

    fn takes_a_screen(&mut self, screen: &Screen) {
        let rows = self.rows.entry(screen.terminal).or_default();
        rows.resize(usize::from(screen.size.rows), String::new());
        for changed in &screen.rows {
            rows[usize::from(changed.place)] = text_of(&changed.row);
        }
        if !screen.more_follows {
            self.send(&FromViewer::Taken(Taken {
                terminal: screen.terminal,
                sequence: screen.sequence,
            }));
        }
    }

    fn takes_a_message(&mut self) {
        match self.next_message() {
            FromHolder::Tabs(tabs) => self.tabs = Some(tabs),
            FromHolder::Terminal(terminal) => {
                self.states.insert(terminal.number, terminal.state);
            }
            FromHolder::Screen(screen) => self.takes_a_screen(&screen),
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

    fn until(&mut self, is_so: impl Fn(&Self) -> bool) {
        while !is_so(self) {
            self.takes_a_message();
        }
    }

    fn ask(&mut self, make: impl FnOnce(RequestNumber) -> FromViewer) -> Outcome {
        self.requests += 1;
        let request = RequestNumber(self.requests);
        self.send(&make(request));
        self.until(|viewer| viewer.outcomes.contains_key(&request));
        self.outcomes[&request].clone()
    }

    pub fn asks_to_open(&mut self, words: &[&str]) -> Outcome {
        self.ask(|request| {
            FromViewer::ChangeTabs(ChangeTabs {
                request,
                change: TabChange::Open(opening(words)),
            })
        })
    }

    pub fn opens(&mut self, words: &[&str]) -> TerminalNumber {
        let outcome = self.asks_to_open(words);
        let Outcome::AcceptedWithTab(number) = outcome else {
            panic!("no tab was opened: {outcome:?}");
        };
        let tabs = self.tabs.as_deref().unwrap();
        let tab = tabs.iter().find(|tab| tab.number == number).unwrap();
        let terminal = tab.agent;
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
        terminal
    }

    pub fn starts_again(&mut self, terminal: TerminalNumber) -> Outcome {
        self.ask(|request| {
            FromViewer::Start(Start {
                request,
                terminal,
                room: room(80, 24),
            })
        })
    }

    pub fn has_room(&mut self, terminal: TerminalNumber, room: Room) {
        self.send(&FromViewer::Size(NewRoom { terminal, room }));
    }

    pub fn types(&mut self, terminal: TerminalNumber, text: &str) {
        self.send(&FromViewer::Input(Input {
            terminal,
            source: InputSource::Typed,
            known_refusals_with_input_full: 0,
            bytes: text.as_bytes().to_vec(),
        }));
    }

    pub fn text(&self, terminal: TerminalNumber) -> String {
        self.rows
            .get(&terminal)
            .map_or_default(|rows| rows.join("\n"))
    }

    pub fn until_it_shows(&mut self, terminal: TerminalNumber, text: &str) {
        self.until(|viewer| viewer.text(terminal).contains(text));
    }

    pub fn has_the_line(&self, terminal: TerminalNumber, line: &str) -> bool {
        self.rows
            .get(&terminal)
            .is_some_and(|rows| rows.iter().any(|row| row == line))
    }

    pub fn until_it_has_the_line(&mut self, terminal: TerminalNumber, line: &str) {
        self.until(|viewer| viewer.has_the_line(terminal, line));
    }

    pub fn until_it_ended(&mut self, terminal: TerminalNumber) -> End {
        loop {
            if let Some(State::Ended(end)) = self.states.get(&terminal) {
                return *end;
            }
            self.takes_a_message();
        }
    }
}
