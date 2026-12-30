#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;

use hanji_protocol::answer::{Answer, Outcome, Refusal};
use hanji_protocol::closing::{Closing, Reason};
use hanji_protocol::first::{FirstAnswer, FirstMessage, HolderNumber};
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::kind::FIRST_VERSION_WITH_A_NAMED_DISTRIBUTION;
use hanji_protocol::numbers::{
    Numbering, RequestNumber, SequenceNumber, TabNumber, TerminalNumber,
};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::row::Row;
use hanji_protocol::screen::{
    Cursor, CursorShape, History, Modes, MouseReports, Screen, ScreenInUse, SetModes,
};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{State, Terminal, TerminalInADistribution};
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{FromViewer, InputSource, ReadHistory, Show, Shown};

const BYTES_READ_AT_ONCE: usize = 65_536;
pub const VERSION_OF_THE_APP: &str = env!("CARGO_PKG_VERSION");
pub const NEWER_THAN_THE_APP: &str = "99.0.0";

#[derive(Debug)]
struct Viewer {
    stream: UnixStream,
    purpose: Option<Purpose>,
    incoming: Vec<u8>,
    outgoing: Vec<u8>,
    is_gone: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnswerToAShow {
    EveryScreen,
    ScreensWithOutput,
    Nothing,
}

#[derive(Debug)]
pub struct HolderOfATest {
    listener: Option<UnixListener>,
    viewers: Vec<Viewer>,
    pub number: u8,
    pub version: String,
    pub spoken: Versions,
    pub agreed_versions: Vec<u16>,
    pub answers_a_first_message: bool,
    pub turns_away_with: Option<Reason>,
    pub answers_a_handover_with: Reason,
    pub tabs: Vec<Tab>,
    pub terminals: Vec<Terminal>,
    distributions: BTreeMap<TerminalNumber, String>,
    pub screens: Vec<Screen>,
    pub history: Vec<Row>,
    pub number_of_the_oldest_row: u64,
    pub answers_a_show_with: AnswerToAShow,
    pub answers_a_read: bool,
    pub quick_shell: Option<TerminalNumber>,
    pub heard: Vec<FromViewer>,
    shown: Vec<TerminalNumber>,
    pub count_of_the_messages: u64,
    pub count_of_the_attached: usize,
    pub count_of_the_handovers: usize,
}

pub fn terminal(number: u64, state: State) -> Terminal {
    Terminal {
        number: TerminalNumber(number),
        state,
        size: None,
        title: None,
        records: Vec::new(),
    }
}

fn screen_without_output(shown: &Shown) -> Screen {
    Screen {
        terminal: shown.terminal,
        sequence: sequence(0),
        size: shown.room.size,
        in_use: ScreenInUse::Main {
            number_of_the_oldest_row: 0,
            number_of_the_first_row: 0,
        },
        numbering: Numbering(1),
        cursor: Cursor {
            row: 0,
            column: 0,
            is_shown: true,
            shape: CursorShape::OfTheViewer,
            blinks: None,
        },
        modes: Modes {
            set: SetModes::default(),
            mouse: MouseReports::None,
            level_of_modify_other_keys: 0,
            keyboard_flags: 0,
        },
        rows: Vec::new(),
        more_follows: false,
    }
}

impl Viewer {
    fn put(&mut self, message: &FromHolder) {
        self.outgoing.extend(message.to_bytes().unwrap());
    }

    fn write(&mut self) {
        while !self.outgoing.is_empty() {
            match self.stream.write(&self.outgoing) {
                Ok(count) => drop(self.outgoing.drain(..count)),
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => return,
                Err(_) => {
                    self.is_gone = true;
                    return;
                }
            }
        }
    }

    fn read(&mut self) {
        let mut bytes = vec![0; BYTES_READ_AT_ONCE];
        loop {
            match self.stream.read(&mut bytes) {
                Ok(0) => {
                    self.is_gone = true;
                    return;
                }
                Ok(count) => self.incoming.extend(&bytes[..count]),
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => return,
                Err(_) => {
                    self.is_gone = true;
                    return;
                }
            }
        }
    }

    fn first_message(&mut self) -> Option<FirstMessage> {
        let (first, rest) = FirstMessage::at_the_start(&self.incoming).unwrap()?;
        let rest = rest.to_vec();
        self.incoming = rest;
        Some(first)
    }

    fn next_message(&mut self) -> Option<FromViewer> {
        let (message, rest) = message_at_the_start(&self.incoming).unwrap()?;
        let read = FromViewer::read(message, Purpose::Attach).unwrap();
        let rest = rest.to_vec();
        self.incoming = rest;
        Some(read)
    }
}

impl HolderOfATest {
    pub fn with(tabs: Vec<Tab>) -> Self {
        let terminals = tabs
            .iter()
            .flat_map(|tab| [Some(tab.agent), tab.drawer])
            .flatten()
            .map(|number| terminal(number.0, State::Running))
            .collect();
        Self {
            listener: None,
            viewers: Vec::new(),
            number: 1,
            version: VERSION_OF_THE_APP.to_owned(),
            spoken: SPOKEN,
            agreed_versions: Vec::new(),
            answers_a_first_message: true,
            turns_away_with: None,
            answers_a_handover_with: Reason::TrialFailed,
            tabs,
            terminals,
            distributions: BTreeMap::new(),
            screens: Vec::new(),
            history: Vec::new(),
            number_of_the_oldest_row: 0,
            answers_a_show_with: AnswerToAShow::EveryScreen,
            answers_a_read: true,
            quick_shell: None,
            heard: Vec::new(),
            shown: Vec::new(),
            count_of_the_messages: 0,
            count_of_the_attached: 0,
            count_of_the_handovers: 0,
        }
    }

    pub fn begin(&mut self, socket: &Path) {
        fs::create_dir_all(socket.parent().unwrap()).unwrap();
        fs::remove_file(socket).unwrap_or_default();
        let listener = UnixListener::bind(socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        self.listener = Some(listener);
    }

    pub fn end(&mut self, socket: &Path) {
        self.listener = None;
        for viewer in self.viewers.drain(..) {
            viewer.stream.shutdown(Shutdown::Both).unwrap_or_default();
        }
        self.shown.clear();
        fs::remove_file(socket).unwrap_or_default();
    }

    pub fn close_with(&mut self, reason: Reason, handled_messages: u64) {
        self.tell(&FromHolder::Closing(Closing {
            reason,
            handled_messages,
        }));
        for viewer in &mut self.viewers {
            viewer.write();
        }
        self.viewers.clear();
        self.shown.clear();
    }

    pub fn tell(&mut self, message: &FromHolder) {
        for viewer in &mut self.viewers {
            if viewer.purpose == Some(Purpose::Attach) {
                viewer.put(message);
            }
        }
    }

    pub fn answer(&mut self, request: RequestNumber, outcome: Outcome) {
        self.tell(&FromHolder::Answer(Answer { request, outcome }));
    }

    pub fn last_change(&self) -> RequestNumber {
        let changes = self
            .heard
            .iter()
            .filter(|message| matches!(message, FromViewer::ChangeTabs(_) | FromViewer::Start(_)));
        changes.filter_map(FromViewer::request).next_back().unwrap()
    }

    pub fn refuse_the_last(&mut self, refusal: Refusal) {
        self.answer(self.last_change(), Outcome::Refused(refusal));
    }

    pub fn accept_the_last_with(&mut self, tab: u64) {
        let opened = Outcome::AcceptedWithTab(TabNumber(tab));
        self.answer(self.last_change(), opened);
    }

    pub fn accept_the_last(&mut self) {
        self.answer(self.last_change(), Outcome::Accepted);
    }

    pub fn show(&mut self, screen: Screen) {
        if self.shown.contains(&screen.terminal) {
            self.tell(&FromHolder::Screen(screen.clone()));
        }
        let mut kept = screen;
        let before = self
            .screens
            .iter()
            .position(|held| held.terminal == kept.terminal)
            .map(|place| self.screens.remove(place))
            .filter(|before| before.size == kept.size && before.in_use == kept.in_use);
        for changed in before.into_iter().flat_map(|before| before.rows) {
            if kept.rows.iter().all(|row| row.place != changed.place) {
                kept.rows.push(changed);
            }
        }
        kept.rows.sort_by_key(|row| row.place);
        self.screens.push(kept);
    }

    pub fn take_the_tabs(&mut self, tabs: Vec<Tab>) {
        let numbers = tabs.iter().flat_map(|tab| [Some(tab.agent), tab.drawer]);
        for number in numbers.flatten() {
            if self.terminals.iter().all(|held| held.number != number) {
                self.set_the_state_of(number.0, State::Running);
            }
        }
        self.tabs = tabs;
        self.tell(&FromHolder::Tabs(self.tabs.clone()));
    }

    fn message_about(&self, terminal: Terminal) -> FromHolder {
        if terminal.state == State::Running
            && self.spoken.highest >= FIRST_VERSION_WITH_A_NAMED_DISTRIBUTION
            && let Some(distribution) = self.distributions.get(&terminal.number).cloned()
        {
            FromHolder::TerminalInADistribution(TerminalInADistribution {
                terminal,
                distribution,
            })
        } else {
            FromHolder::Terminal(terminal)
        }
    }

    pub fn set_the_terminal(&mut self, terminal: Terminal) {
        self.terminals.retain(|held| held.number != terminal.number);
        self.tell(&self.message_about(terminal.clone()));
        self.terminals.push(terminal);
    }

    pub fn runs_in_the_distribution(&mut self, number: u64, name: &str) {
        self.distributions
            .insert(TerminalNumber(number), name.to_owned());
        self.set_the_state_of(number, State::Running);
    }

    pub fn runs_in_no_distribution(&mut self, number: u64) {
        self.distributions.remove(&TerminalNumber(number));
        self.set_the_state_of(number, State::Running);
    }

    pub fn set_the_state_of(&mut self, number: u64, state: State) {
        self.set_the_terminal(terminal(number, state));
    }

    fn open_the_quick_shell(&mut self, terminal: TerminalNumber, request: RequestNumber) {
        let before = self.terminals.iter().find(|held| held.number == terminal);
        if before.is_none_or(|held| held.state != State::Running) {
            self.screens.retain(|screen| screen.terminal != terminal);
            self.set_the_state_of(terminal.0, State::Starting);
        }
        self.set_the_state_of(terminal.0, State::Running);
        self.answer(request, Outcome::AcceptedWithTerminal(terminal));
    }

    pub fn advance(&mut self) -> bool {
        let mut did_something = self.take_a_new_viewer();
        let mut messages = Vec::new();
        for viewer in &mut self.viewers {
            let bytes_before = viewer.incoming.len();
            viewer.read();
            did_something |= viewer.incoming.len() > bytes_before;
            if viewer.purpose.is_some() {
                while let Some(message) = viewer.next_message() {
                    messages.push(message);
                }
            }
        }
        did_something |= !messages.is_empty();
        for message in messages {
            self.count_of_the_messages += 1;
            if let FromViewer::Show(show) = &message
                && self.answers_a_show_with != AnswerToAShow::Nothing
            {
                self.answer_a_show(show);
            }
            if let FromViewer::ReadHistory(read) = &message
                && self.answers_a_read
            {
                self.answer_a_read(read);
            }
            if let FromViewer::OpenQuickTerminal(open) = &message
                && let Some(terminal) = self.quick_shell
            {
                self.open_the_quick_shell(terminal, open.request);
            }
            self.heard.push(message);
        }
        did_something |= self.answer_the_first_messages();
        for viewer in &mut self.viewers {
            did_something |= !viewer.outgoing.is_empty();
            viewer.write();
        }
        self.viewers.retain(|viewer| !viewer.is_gone);
        did_something
    }

    fn take_a_new_viewer(&mut self) -> bool {
        let Some(listener) = &self.listener else {
            return false;
        };
        let Ok((stream, _)) = listener.accept() else {
            return false;
        };
        stream.set_nonblocking(true).unwrap();
        self.viewers.push(Viewer {
            stream,
            purpose: None,
            incoming: Vec::new(),
            outgoing: Vec::new(),
            is_gone: false,
        });
        true
    }

    fn tabs_and_terminals(&self) -> Vec<FromHolder> {
        [FromHolder::Tabs(self.tabs.clone())]
            .into_iter()
            .chain(
                self.terminals
                    .iter()
                    .map(|terminal| self.message_about(terminal.clone())),
            )
            .collect()
    }

    fn become_the_version_of_the_app(&mut self) {
        VERSION_OF_THE_APP.clone_into(&mut self.version);
        self.turns_away_with = None;
        self.close_with(Reason::HandedOver, self.count_of_the_messages);
    }

    fn answer_the_first_messages(&mut self) -> bool {
        if !self.answers_a_first_message {
            return false;
        }
        let tabs_and_terminals = self.tabs_and_terminals();
        let mut did_something = false;
        for viewer in &mut self.viewers {
            if viewer.purpose.is_some() {
                continue;
            }
            let Some(first) = viewer.first_message() else {
                continue;
            };
            did_something = true;
            let turned_away_with = if first.purpose == Purpose::TakeOver {
                self.count_of_the_handovers += 1;
                Some(self.answers_a_handover_with.clone())
            } else {
                self.turns_away_with.clone()
            };
            if let Some(reason) = turned_away_with {
                viewer.put(&FromHolder::Closing(Closing {
                    reason,
                    handled_messages: 0,
                }));
                viewer.write();
                viewer.is_gone = true;
                if first.purpose == Purpose::TakeOver
                    && self.answers_a_handover_with == Reason::HandedOver
                {
                    self.become_the_version_of_the_app();
                    return true;
                }
                continue;
            }
            viewer.purpose = Some(first.purpose);
            self.count_of_the_attached += 1;
            self.count_of_the_messages = 0;
            let agreed_version = self.spoken.highest_common_with(first.versions).unwrap();
            self.agreed_versions.push(agreed_version);
            viewer.put(&FromHolder::FirstAnswer(FirstAnswer {
                agreed_version,
                number_of_the_holder: HolderNumber([self.number; 16]),
                version_of_the_holder: self.version.clone(),
            }));
            for message in &tabs_and_terminals {
                viewer.put(message);
            }
        }
        did_something
    }

    fn screen_now(&self, shown: &Shown) -> Option<Screen> {
        let written = self
            .screens
            .iter()
            .find(|screen| screen.terminal == shown.terminal);
        let runs = || {
            self.terminals
                .iter()
                .any(|held| held.number == shown.terminal && held.state == State::Running)
        };
        let shows_each = self.answers_a_show_with == AnswerToAShow::EveryScreen;
        written
            .cloned()
            .or_else(|| (shows_each && runs()).then(|| screen_without_output(shown)))
    }

    fn answer_a_show(&mut self, show: &Show) {
        self.answer(show.request, Outcome::Accepted);
        self.shown = show.terminals.iter().map(|shown| shown.terminal).collect();
        let shown: Vec<Screen> = show
            .terminals
            .iter()
            .filter_map(|shown| self.screen_now(shown))
            .collect();
        for screen in shown {
            self.tell(&FromHolder::Screen(screen));
        }
    }

    pub fn answer_a_read(&mut self, read: &ReadHistory) {
        let first = read.first_row.max(self.number_of_the_oldest_row);
        let end = read.first_row + u64::from(read.count);
        let rows = (0..)
            .zip(&self.history)
            .filter(|(number, _)| (first..end).contains(number))
            .map(|(_, row)| row.clone())
            .collect();
        let history = History {
            request: read.request,
            numbering: read.numbering,
            number_of_the_oldest_row: self.number_of_the_oldest_row,
            number_of_the_first_row: first,
            rows,
            more_follows: false,
        };
        for part in history.in_parts().unwrap() {
            self.tell(&FromHolder::History(part));
        }
    }

    pub fn typed_into(&self, number: u64) -> Vec<u8> {
        self.inputs_of(number)
            .into_iter()
            .flat_map(|(_, bytes)| bytes)
            .collect()
    }

    pub fn inputs_of(&self, number: u64) -> Vec<(InputSource, Vec<u8>)> {
        self.heard
            .iter()
            .filter_map(|message| {
                if let FromViewer::Input(input) = message
                    && input.terminal == TerminalNumber(number)
                {
                    Some((input.source, input.bytes.clone()))
                } else {
                    None
                }
            })
            .collect()
    }
}

pub fn sequence(change: u64) -> SequenceNumber {
    SequenceNumber { engine: 1, change }
}
