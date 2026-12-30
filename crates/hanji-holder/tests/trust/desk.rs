#![cfg(test)]

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::answer::Outcome;
use hanji_protocol::closing::Closing;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{Numbering, RequestNumber, Room, Size, TabNumber, TerminalNumber};
use hanji_protocol::row::{Cell, Row};
use hanji_protocol::screen::{Screen, ScreenInUse};
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, Tab, TabChange};
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{FromViewer, Input, InputSource, ReadHistory, Show, Shown, Taken};

use crate::relay_of_a_test::Guest;
use crate::visit::{Visit, first_message_that_names};
use crate::world::{PATIENCE, World};

pub const ROOM: Room = Room {
    size: Size {
        columns: 80,
        rows: 24,
    },
    width_of_a_cell: 8,
    height_of_a_cell: 16,
};

const PAUSE: Duration = Duration::from_millis(5);
const MOST_ROWS_OF_A_READING: u32 = 1_000;

pub trait Line {
    fn writes(&mut self, bytes: &[u8]);
    fn hears(&mut self) -> Vec<FromHolder>;
}

pub struct OverAChannel {
    pub visit: Visit,
    pub relay: Guest,
    count_of_the_heard: usize,
}

pub struct OverTheSocket {
    stream: UnixStream,
    came: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Shows {
    pub rows: Vec<String>,
    numbering: Option<Numbering>,
    pub oldest_row: u64,
    pub first_row: u64,
}

pub struct Desk<L> {
    pub line: L,
    pub agreed_version: Option<u16>,
    pub tabs: Option<Vec<Tab>>,
    pub shown: BTreeMap<TerminalNumber, Shows>,
    pub outcomes: BTreeMap<RequestNumber, Outcome>,
    pub closing: Option<Closing>,
    pub count_of_the_sent: u64,
    histories: BTreeMap<RequestNumber, (Vec<String>, bool)>,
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

pub fn opening(lines: &str) -> Opening {
    Opening {
        folder: "/usr/share".to_owned(),
        start: Command {
            program: "/bin/sh".to_owned(),
            arguments: vec!["-c".to_owned(), lines.to_owned()],
        },
        resume: None,
        room: ROOM,
        only_when_there_is_none: false,
    }
}

impl Line for OverAChannel {
    fn writes(&mut self, bytes: &[u8]) {
        self.visit.writes(bytes);
        self.visit.sends(&self.relay);
    }

    fn hears(&mut self) -> Vec<FromHolder> {
        self.visit.goes_on(&mut self.relay);
        let heard = self.visit.messages().split_off(self.count_of_the_heard);
        self.count_of_the_heard += heard.len();
        heard
    }
}

impl Line for OverTheSocket {
    fn writes(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).unwrap();
    }

    fn hears(&mut self) -> Vec<FromHolder> {
        let mut bytes = vec![0; 65_536];
        match self.stream.read(&mut bytes) {
            Ok(count) => self.came.extend(&bytes[..count]),
            Err(cause) if cause.kind() == ErrorKind::WouldBlock => thread::sleep(PAUSE),
            Err(cause) => panic!("the socket of the holder: {cause}"),
        }
        let mut heard = Vec::new();
        while let Some((message, rest)) = message_at_the_start(&self.came).unwrap() {
            let (message, rest) = (FromHolder::read(message).unwrap(), rest.to_vec());
            self.came = rest;
            heard.push(message);
        }
        heard
    }
}

impl Shows {
    fn take(&mut self, screen: &Screen) {
        self.numbering = Some(screen.numbering);
        self.rows
            .resize(usize::from(screen.size.rows), String::new());
        for changed in &screen.rows {
            self.rows[usize::from(changed.place)] = text_of(&changed.row);
        }
        if let ScreenInUse::Main {
            number_of_the_oldest_row,
            number_of_the_first_row,
        } = screen.in_use
        {
            self.oldest_row = number_of_the_oldest_row;
            self.first_row = number_of_the_first_row;
        }
    }

    pub fn has(&self, text: &str) -> bool {
        self.rows.iter().any(|row| row.contains(text))
    }
}

impl Desk<OverAChannel> {
    pub fn elsewhere(visit: Visit, relay: Guest) -> Self {
        Self::elsewhere_that_speaks(SPOKEN, visit, relay)
    }

    pub fn elsewhere_that_speaks(versions: Versions, visit: Visit, relay: Guest) -> Self {
        let line = OverAChannel {
            visit,
            relay,
            count_of_the_heard: 0,
        };
        Self::over(line, versions)
    }
}

impl Desk<OverTheSocket> {
    pub fn at_the_computer(world: &World) -> Self {
        let stream = UnixStream::connect(world.socket("holder.sock")).unwrap();
        stream.set_read_timeout(Some(PAUSE)).unwrap();
        let line = OverTheSocket {
            stream,
            came: Vec::new(),
        };
        Self::over(line, SPOKEN)
    }
}

impl<L: Line> Desk<L> {
    fn over(line: L, versions: Versions) -> Self {
        let mut desk = Self {
            line,
            agreed_version: None,
            tabs: None,
            shown: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            closing: None,
            count_of_the_sent: 0,
            histories: BTreeMap::new(),
            requests: 0,
        };
        desk.line.writes(&first_message_that_names(versions));
        desk.until("the list of the tabs", |desk| desk.tabs.is_some());
        desk
    }

    pub fn sends(&mut self, message: &FromViewer) {
        self.count_of_the_sent += 1;
        self.line.writes(&message.to_bytes().unwrap());
    }

    pub fn goes_on(&mut self) {
        for message in self.line.hears() {
            match message {
                FromHolder::Tabs(tabs) => self.tabs = Some(tabs),
                FromHolder::Screen(screen) => self.take_the_screen(&screen),
                FromHolder::History(history) => {
                    let (rows, is_whole) = self.histories.entry(history.request).or_default();
                    rows.extend(history.rows.iter().map(text_of));
                    *is_whole = !history.more_follows;
                }
                FromHolder::Answer(answer) => {
                    self.outcomes.insert(answer.request, answer.outcome);
                }
                FromHolder::Closing(closing) => self.closing = Some(closing),
                FromHolder::FirstAnswer(first) => self.agreed_version = Some(first.agreed_version),
                FromHolder::Terminal(_)
                | FromHolder::TerminalInADistribution(_)
                | FromHolder::InputRefused(_)
                | FromHolder::SizeRefused(_)
                | FromHolder::Records(_)
                | FromHolder::Bell(_)
                | FromHolder::Clipboard(_) => {}
            }
        }
    }

    fn take_the_screen(&mut self, screen: &Screen) {
        self.shown.entry(screen.terminal).or_default().take(screen);
        if !screen.more_follows && self.closing.is_none() {
            self.sends(&FromViewer::Taken(Taken {
                terminal: screen.terminal,
                sequence: screen.sequence,
            }));
        }
    }

    pub fn until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        let began = Instant::now();
        while !is_so(self) {
            assert!(
                began.elapsed() < PATIENCE,
                "waited for {what} and got {:?}",
                self.shown
            );
            self.goes_on();
        }
    }

    fn request(&mut self, make: impl FnOnce(RequestNumber) -> FromViewer) -> RequestNumber {
        self.requests += 1;
        let request = RequestNumber(self.requests);
        self.sends(&make(request));
        request
    }

    pub fn asks(&mut self, make: impl FnOnce(RequestNumber) -> FromViewer) -> Outcome {
        let request = self.request(make);
        self.until("an answer", |desk| desk.outcomes.contains_key(&request));
        self.outcomes[&request].clone()
    }

    pub fn changes(&mut self, change: TabChange) -> Outcome {
        self.asks(|request| FromViewer::ChangeTabs(ChangeTabs { request, change }))
    }

    pub fn tab(&self, number: TabNumber) -> Tab {
        let mut tabs = self.tabs.iter().flatten();
        tabs.find(|tab| tab.number == number).unwrap().clone()
    }

    pub fn tab_with(&self, agent: TerminalNumber) -> TabNumber {
        let mut tabs = self.tabs.iter().flatten();
        tabs.find(|tab| tab.agent == agent).unwrap().number
    }

    pub fn opens(&mut self, opening: Opening) -> Tab {
        let outcome = self.changes(TabChange::Open(opening));
        let Outcome::AcceptedWithTab(number) = outcome else {
            panic!("no tab was opened: {outcome:?}");
        };
        self.tab(number)
    }

    pub fn looks_at(&mut self, terminals: &[TerminalNumber]) {
        let terminals = terminals
            .iter()
            .map(|terminal| Shown {
                terminal: *terminal,
                room: ROOM,
                since: None,
            })
            .collect();
        let outcome = self.asks(|request| FromViewer::Show(Show { request, terminals }));
        assert_eq!(outcome, Outcome::Accepted);
    }

    pub fn types(&mut self, terminal: TerminalNumber, text: &str) {
        self.sends(&typed(terminal, text));
    }

    pub fn until_it_shows(&mut self, terminal: TerminalNumber, text: &str) {
        self.until(text, |desk| {
            desk.shown
                .get(&terminal)
                .is_some_and(|shows| shows.has(text))
        });
    }

    pub fn rows_above_the_screen(&mut self, terminal: TerminalNumber) -> Vec<String> {
        let shows = self.shown[&terminal].clone();
        let mut rows = Vec::new();
        let mut first_row = shows.oldest_row;
        while first_row < shows.first_row {
            let count = u32::try_from(shows.first_row - first_row)
                .unwrap()
                .min(MOST_ROWS_OF_A_READING);
            let request = self.request(|request| {
                FromViewer::ReadHistory(ReadHistory {
                    request,
                    terminal,
                    numbering: shows.numbering.unwrap(),
                    first_row,
                    count,
                })
            });
            self.until("a history", |desk| {
                desk.histories
                    .get(&request)
                    .is_some_and(|(_, is_whole)| *is_whole)
            });
            rows.extend(self.histories.remove(&request).unwrap().0);
            first_row += u64::from(count);
        }
        rows
    }
}

pub fn typed(terminal: TerminalNumber, text: &str) -> FromViewer {
    FromViewer::Input(Input {
        terminal,
        source: InputSource::Typed,
        known_refusals_with_input_full: 0,
        bytes: text.as_bytes().to_vec(),
    })
}
