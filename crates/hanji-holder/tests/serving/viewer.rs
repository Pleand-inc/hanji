#![cfg(test)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

use hanji_protocol::answer::{InputRefusal, Outcome, Records, Refusal};
use hanji_protocol::closing::{Closing, Reason};
use hanji_protocol::first::{FirstAnswer, FirstMessage};
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, length_in};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{
    Numbering, RequestNumber, Room, SequenceNumber, Size, TabNumber, TerminalNumber,
};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::row::{Cell, Row};
use hanji_protocol::screen::{Cursor, History, Modes, Screen, ScreenInUse};
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, Tab, TabChange};
use hanji_protocol::terminal::{End, State, Status, Terminal, TerminalInADistribution};
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{
    FromViewer, Input, InputSource, Looking, NewRoom, OpenQuickTerminal, ReadHistory, Show, Shown,
    Start, Taken,
};

use crate::world::PATIENCE;

pub const ROOM: Room = room(80, 24);
pub const PLACE_OF_A_NEW_TAB: &str = "share";
pub const NO_SCREEN: [&Screen; 0] = [];

pub const fn room(columns: u16, rows: u16) -> Room {
    Room {
        size: Size { columns, rows },
        width_of_a_cell: 8,
        height_of_a_cell: 16,
    }
}

pub fn first_message(purpose: Purpose) -> FirstMessage {
    FirstMessage {
        versions: SPOKEN,
        purpose,
        version_of_the_program: "0.0.1".to_owned(),
    }
}

pub fn text_of(row: &Row) -> String {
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

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Picture {
    pub sequence: SequenceNumber,
    pub size: Size,
    pub in_use: ScreenInUse,
    pub numbering: Numbering,
    pub cursor: Cursor,
    pub modes: Modes,
    pub rows: Vec<String>,
}

impl Picture {
    fn of(screen: &Screen, before: Option<&Self>) -> Self {
        let mut rows = before.map_or_default(|before| before.rows.clone());
        rows.resize(usize::from(screen.size.rows), String::new());
        for changed in &screen.rows {
            rows[usize::from(changed.place)] = text_of(&changed.row);
        }
        Self {
            sequence: screen.sequence,
            size: screen.size,
            in_use: screen.in_use,
            numbering: screen.numbering,
            cursor: screen.cursor,
            modes: screen.modes,
            rows,
        }
    }

    pub fn text(&self) -> String {
        self.rows.join("\n")
    }

    fn oldest_and_first_row(&self) -> (u64, u64) {
        match self.in_use {
            ScreenInUse::Main {
                number_of_the_oldest_row,
                number_of_the_first_row,
            } => (number_of_the_oldest_row, number_of_the_first_row),
            ScreenInUse::Alternate => panic!("the alternate screen numbers no row"),
        }
    }

    pub fn oldest_row(&self) -> u64 {
        self.oldest_and_first_row().0
    }

    pub fn first_row(&self) -> u64 {
        self.oldest_and_first_row().1
    }
}

pub struct Viewer {
    pub stream: UnixStream,
    pub takes_its_screens: bool,
    pub greeting: Option<FirstAnswer>,
    pub tabs: Vec<Tab>,
    pub terminals: BTreeMap<TerminalNumber, Terminal>,
    pub pictures: BTreeMap<TerminalNumber, Picture>,
    pub outcomes: BTreeMap<RequestNumber, Outcome>,
    pub histories: BTreeMap<RequestNumber, Vec<History>>,
    pub input_refusals: Vec<(TerminalNumber, InputRefusal)>,
    pub size_refusals: Vec<TerminalNumber>,
    pub records: Vec<Records>,
    pub closing: Option<Closing>,
    pub got: Vec<FromHolder>,
    pub sent: u64,
    requests: u64,
}

impl Viewer {
    pub fn silent_over(stream: UnixStream) -> Self {
        stream.set_read_timeout(Some(PATIENCE)).unwrap();
        stream.set_write_timeout(Some(PATIENCE)).unwrap();
        Self {
            stream,
            takes_its_screens: true,
            greeting: None,
            tabs: Vec::new(),
            terminals: BTreeMap::new(),
            pictures: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            histories: BTreeMap::new(),
            input_refusals: Vec::new(),
            size_refusals: Vec::new(),
            records: Vec::new(),
            closing: None,
            got: Vec::new(),
            sent: 0,
            requests: 0,
        }
    }

    pub fn that_begins_with(stream: UnixStream, first: &FirstMessage) -> Self {
        let mut viewer = Self::silent_over(stream);
        viewer.send_bytes(&first.to_bytes().unwrap());
        viewer
    }

    pub fn over(stream: UnixStream, purpose: Purpose) -> Self {
        Self::that_begins_with(stream, &first_message(purpose))
    }

    pub fn attached_over(stream: UnixStream) -> Self {
        let mut viewer = Self::over(stream, Purpose::Attach);
        viewer.until("the list of the tabs", |viewer| {
            viewer
                .got
                .iter()
                .any(|message| matches!(message, FromHolder::Tabs(_)))
        });
        viewer.ping();
        viewer
    }

    pub fn that_speaks(stream: UnixStream, versions: Versions) -> Self {
        let first = FirstMessage {
            versions,
            ..first_message(Purpose::Attach)
        };
        Self::that_begins_with(stream, &first)
    }

    pub fn send_bytes(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).unwrap();
    }

    pub fn send(&mut self, message: &FromViewer) {
        self.sent += 1;
        self.send_bytes(&message.to_bytes().unwrap());
    }

    fn next_message(&mut self) -> Option<FromHolder> {
        let mut length = [0; BYTES_OF_THE_LENGTH];
        self.stream.read_exact(&mut length).ok()?;
        let mut message = vec![0; length_in(length).unwrap()];
        self.stream.read_exact(&mut message).unwrap();
        Some(FromHolder::read(&message).unwrap())
    }

    pub fn takes_a_message(&mut self) -> bool {
        let Some(message) = self.next_message() else {
            return false;
        };
        self.got.push(message.clone());
        match message {
            FromHolder::FirstAnswer(answer) => self.greeting = Some(answer),
            FromHolder::Tabs(tabs) => self.tabs = tabs,
            FromHolder::Terminal(terminal)
            | FromHolder::TerminalInADistribution(TerminalInADistribution { terminal, .. }) => {
                self.terminals.insert(terminal.number, terminal);
            }
            FromHolder::Screen(screen) => self.takes_a_screen(&screen),
            FromHolder::History(history) => {
                self.histories
                    .entry(history.request)
                    .or_default()
                    .push(history);
            }
            FromHolder::Answer(answer) => {
                assert!(
                    self.outcomes
                        .insert(answer.request, answer.outcome)
                        .is_none(),
                    "a request was answered twice"
                );
            }
            FromHolder::InputRefused(refused) => {
                self.input_refusals
                    .push((refused.terminal, refused.refusal));
            }
            FromHolder::SizeRefused(refused) => self.size_refusals.push(refused.terminal),
            FromHolder::Records(records) => self.records.push(records),
            FromHolder::Closing(closing) => self.closing = Some(closing),
            FromHolder::Bell(_) | FromHolder::Clipboard(_) => {}
        }
        true
    }

    fn takes_a_screen(&mut self, screen: &Screen) {
        let picture = Picture::of(screen, self.pictures.get(&screen.terminal));
        self.pictures.insert(screen.terminal, picture);
        if self.takes_its_screens && !screen.more_follows {
            self.takes(screen.terminal);
        }
    }

    pub fn takes(&mut self, terminal: TerminalNumber) {
        let sequence = self.pictures[&terminal].sequence;
        let taken = FromViewer::Taken(Taken { terminal, sequence });
        self.sent += 1;
        self.stream
            .write_all(&taken.to_bytes().unwrap())
            .unwrap_or_default();
    }

    pub fn until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        while !is_so(self) {
            assert!(
                self.takes_a_message(),
                "nothing more came before {what}: {:?}",
                self.closing
            );
        }
    }

    pub fn last_word_of_the_holder(&mut self) -> Option<Closing> {
        while self.takes_a_message() {}
        self.closing.take()
    }

    pub fn until_it_is_closed(&mut self) -> Option<Reason> {
        self.last_word_of_the_holder().map(|closing| closing.reason)
    }

    pub fn request(&mut self, make: impl FnOnce(RequestNumber) -> FromViewer) -> RequestNumber {
        self.requests += 1;
        let request = RequestNumber(self.requests);
        self.send(&make(request));
        request
    }

    pub fn outcome_of(&mut self, request: RequestNumber) -> Outcome {
        self.until("an answer", |viewer| viewer.outcomes.contains_key(&request));
        self.outcomes[&request].clone()
    }

    pub fn ask(&mut self, make: impl FnOnce(RequestNumber) -> FromViewer) -> Outcome {
        let request = self.request(make);
        self.outcome_of(request)
    }

    pub fn begins_to_change(&mut self, change: TabChange) -> RequestNumber {
        self.request(|request| FromViewer::ChangeTabs(ChangeTabs { request, change }))
    }

    pub fn changes(&mut self, change: TabChange) -> Outcome {
        let request = self.begins_to_change(change);
        self.outcome_of(request)
    }

    pub fn ping(&mut self) {
        assert_eq!(
            self.reads_history(TerminalNumber(u64::MAX), (0, 1)),
            Err(Refusal::TerminalUnknown)
        );
    }

    pub fn begins_to_open(&mut self, opening: Opening) -> RequestNumber {
        self.begins_to_change(TabChange::Open(opening))
    }

    pub fn tab_of(&mut self, request: RequestNumber) -> Tab {
        let outcome = self.outcome_of(request);
        let Outcome::AcceptedWithTab(number) = outcome else {
            panic!("no tab was opened: {outcome:?}");
        };
        self.tab(number)
    }

    pub fn tab(&self, number: TabNumber) -> Tab {
        self.tabs
            .iter()
            .find(|tab| tab.number == number)
            .unwrap()
            .clone()
    }

    pub fn opens(&mut self, words: &[&str]) -> Tab {
        let request = self.begins_to_open(opening(words));
        self.tab_of(request)
    }

    pub fn opens_lines(&mut self, lines: &str) -> Tab {
        self.opens(&["/bin/sh", "-c", lines])
    }

    pub fn opens_lines_in(&mut self, room: Room, lines: &str) -> Tab {
        let request = self.begins_to_open(Opening {
            room,
            ..opening(&["/bin/sh", "-c", lines])
        });
        self.tab_of(request)
    }

    pub fn opens_a_drawer_in(&mut self, tab: TabNumber) -> TerminalNumber {
        assert_eq!(
            self.changes(TabChange::OpenDrawer { tab, room: ROOM }),
            Outcome::Accepted
        );
        self.tab(tab).drawer.unwrap()
    }

    pub fn begins_to_open_the_quick_terminal(&mut self) -> RequestNumber {
        self.request(|request| {
            FromViewer::OpenQuickTerminal(OpenQuickTerminal {
                request,
                room: ROOM,
            })
        })
    }

    pub fn asks_for_the_quick_terminal(&mut self) -> Outcome {
        let request = self.begins_to_open_the_quick_terminal();
        self.outcome_of(request)
    }

    pub fn opens_the_quick_terminal(&mut self) -> TerminalNumber {
        let outcome = self.asks_for_the_quick_terminal();
        let Outcome::AcceptedWithTerminal(terminal) = outcome else {
            panic!("no quick terminal was opened: {outcome:?}");
        };
        terminal
    }

    pub fn begins_to_start(&mut self, terminal: TerminalNumber) -> RequestNumber {
        self.request(|request| {
            FromViewer::Start(Start {
                request,
                terminal,
                room: ROOM,
            })
        })
    }

    pub fn starts(&mut self, terminal: TerminalNumber) -> Outcome {
        let request = self.begins_to_start(terminal);
        self.outcome_of(request)
    }

    pub fn asks_to_show(&mut self, shown: &[Shown]) -> Outcome {
        self.ask(|request| {
            FromViewer::Show(Show {
                request,
                terminals: shown.to_vec(),
            })
        })
    }

    pub fn shows(&mut self, terminals: &[TerminalNumber]) {
        self.shows_in(ROOM, terminals);
    }

    pub fn shows_in(&mut self, room: Room, terminals: &[TerminalNumber]) {
        let shown = terminals
            .iter()
            .map(|terminal| Shown {
                terminal: *terminal,
                room,
                since: None,
            })
            .collect::<Vec<_>>();
        assert_eq!(self.asks_to_show(&shown), Outcome::Accepted);
    }

    pub fn has_room(&mut self, terminal: TerminalNumber, room: Room) {
        self.send(&FromViewer::Size(NewRoom { terminal, room }));
    }

    pub fn gives(&mut self, terminal: TerminalNumber, input: (InputSource, &[u8])) {
        let known_refusals_with_input_full = self
            .input_refusals
            .iter()
            .filter(|refused| **refused == (terminal, InputRefusal::InputFull))
            .count()
            .try_into()
            .unwrap();
        self.send(&FromViewer::Input(Input {
            terminal,
            source: input.0,
            known_refusals_with_input_full,
            bytes: input.1.to_vec(),
        }));
    }

    pub fn types(&mut self, terminal: TerminalNumber, text: &str) {
        self.gives(terminal, (InputSource::Typed, text.as_bytes()));
    }

    pub fn looks_at(&mut self, tab: Option<TabNumber>, is_in_front: bool) {
        self.send(&FromViewer::Looking(Looking { tab, is_in_front }));
    }

    pub fn begins_to_read(&mut self, reading: ReadHistory) -> RequestNumber {
        self.request(|request| FromViewer::ReadHistory(ReadHistory { request, ..reading }))
    }

    pub fn reads_history(
        &mut self,
        terminal: TerminalNumber,
        rows: (u64, u32),
    ) -> Result<Vec<History>, Refusal> {
        let numbering = self
            .pictures
            .get(&terminal)
            .map_or(Numbering(0), |picture| picture.numbering);
        let request = self.begins_to_read(ReadHistory {
            request: RequestNumber(0),
            terminal,
            numbering,
            first_row: rows.0,
            count: rows.1,
        });
        self.history_of(request)
    }

    pub fn history_of(&mut self, request: RequestNumber) -> Result<Vec<History>, Refusal> {
        self.until("a history", |viewer| {
            viewer.outcomes.contains_key(&request)
                || viewer
                    .histories
                    .get(&request)
                    .and_then(|parts| parts.last())
                    .is_some_and(|part| !part.more_follows)
        });
        match self.outcomes.get(&request) {
            Some(Outcome::Refused(refusal)) => Err(refusal.clone()),
            Some(
                Outcome::Accepted | Outcome::AcceptedWithTab(_) | Outcome::AcceptedWithTerminal(_),
            ) => {
                panic!("a reading was accepted without its rows")
            }
            None => Ok(self.histories[&request].clone()),
        }
    }

    pub fn state_of(&self, terminal: TerminalNumber) -> Option<State> {
        self.terminals.get(&terminal).map(|told| told.state)
    }

    pub fn until_it_ended(&mut self, terminal: TerminalNumber) -> End {
        loop {
            if let Some(State::Ended(end)) = self.state_of(terminal) {
                return end;
            }
            assert!(
                self.takes_a_message(),
                "nothing more came before the end of a program: {:?}",
                self.closing
            );
        }
    }

    pub fn until_it_reports(&mut self, terminal: TerminalNumber, status: Status) {
        self.until("a report", |viewer| {
            viewer.terminals.get(&terminal).is_some_and(|told| {
                told.records
                    .iter()
                    .any(|record| record.id.is_none() && record.status == status)
            })
        });
    }

    pub fn until_its_size_is(&mut self, terminal: TerminalNumber, size: Size) {
        self.until("a picture of another size", |viewer| {
            viewer
                .pictures
                .get(&terminal)
                .is_some_and(|picture| picture.size == size)
        });
    }

    pub fn picture(&self, terminal: TerminalNumber) -> &Picture {
        &self.pictures[&terminal]
    }

    pub fn picture_after_it_is_shown(&mut self, terminal: TerminalNumber) -> u64 {
        self.until("a picture", |viewer| {
            viewer.pictures.contains_key(&terminal)
        });
        self.picture(terminal).first_row()
    }

    pub fn until_it_shows(&mut self, terminal: TerminalNumber, text: &str) {
        self.until(text, |viewer| {
            viewer
                .pictures
                .get(&terminal)
                .is_some_and(|picture| picture.text().contains(text))
        });
    }

    pub fn until_the_texts_are(&mut self, tab: TabNumber, name_and_place: [&str; 2]) {
        self.until("the texts of a tab", |viewer| {
            let tab = viewer.tab(tab);
            [tab.name, tab.place] == name_and_place
        });
    }

    pub fn forgets(&mut self) {
        self.got.clear();
    }

    pub fn screens_of(&self, terminal: TerminalNumber) -> Vec<&Screen> {
        self.got
            .iter()
            .filter_map(|message| {
                if let FromHolder::Screen(screen) = message {
                    Some(screen)
                } else {
                    None
                }
            })
            .filter(|screen| screen.terminal == terminal)
            .collect()
    }

    pub fn place_of(&self, is_it: impl Fn(&FromHolder) -> bool) -> usize {
        self.got.iter().position(is_it).unwrap()
    }

    pub fn place_of_the_answer_to(&self, request: RequestNumber) -> usize {
        self.place_of(
            |message| matches!(message, FromHolder::Answer(answer) if answer.request == request),
        )
    }
}

pub fn opening(words: &[&str]) -> Opening {
    Opening {
        folder: "/usr/share".to_owned(),
        start: command(words),
        resume: None,
        room: ROOM,
        only_when_there_is_none: false,
    }
}

pub fn command(words: &[&str]) -> Command {
    Command {
        program: words[0].to_owned(),
        arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
    }
}
