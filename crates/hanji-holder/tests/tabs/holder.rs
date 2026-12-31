#![cfg(test)]

use std::path::Path;
use std::time::{Duration, Instant};

use hanji_holder::programs::{self, Happened, Wanted};
use hanji_holder::tabs::{Act, ConnectionNumber, Reaction, Sent, StartFailure, Tabs};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{RequestNumber, Room, Size, TabNumber, TerminalNumber};
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, Tab, TabChange};
use hanji_protocol::terminal::{BlockedBy, Status, StatusRecord};
use hanji_protocol::viewer::{Looking, OpenQuickTerminal, Prompt, Secret, Session, Start, Tell};

pub const VIEWER: ConnectionNumber = ConnectionNumber(1);
pub const OTHER_VIEWER: ConnectionNumber = ConnectionNumber(2);
pub const REPORTER: ConnectionNumber = ConnectionNumber(3);

pub const LEFT_BY_THE_PERSON: programs::End = programs::End::Status(0);
pub const FAILED: programs::End = programs::End::Status(1);
pub const KILLED: programs::End = programs::End::Signal(9);

pub const ROOM: Room = Room {
    size: Size {
        columns: 200,
        rows: 50,
    },
    width_of_a_cell: 8,
    height_of_a_cell: 16,
};

pub const HOME: &str = "/Users/person";
pub const PROGRAM: &str = "claude";
pub const PLACE_OF_A_NEW_TAB: &str = "work";
pub const FAMILY_OF_25_BYTES: &str = "👨\u{200D}👩\u{200D}👧\u{200D}👦";

pub struct Holder {
    pub tabs: Tabs,
    pub now: Instant,
    requests: u64,
}

pub fn command(line: &str) -> Command {
    let mut words = line.split(' ').map(str::to_owned);
    Command {
        program: words.next().unwrap(),
        arguments: words.collect(),
    }
}

pub fn opening_with(start: &str) -> Opening {
    Opening {
        folder: "~/work".to_owned(),
        start: command(start),
        resume: None,
        room: ROOM,
        only_when_there_is_none: false,
    }
}

pub fn prompt(text: &str) -> Prompt {
    Prompt {
        text: text.to_owned(),
        folder: None,
    }
}

pub fn prompt_in(folder: &str, text: &str) -> Prompt {
    Prompt {
        folder: Some(folder.to_owned()),
        ..prompt(text)
    }
}

pub fn claude_that_can_resume() -> Opening {
    Opening {
        resume: Some(command("claude --resume {session}")),
        ..opening_with("claude")
    }
}

pub fn outcomes_in(reaction: &Reaction) -> Vec<(ConnectionNumber, Outcome)> {
    reaction
        .answers
        .iter()
        .map(|answered| (answered.to, answered.answer.outcome.clone()))
        .collect()
}

pub fn outcome_in(reaction: &Reaction) -> Outcome {
    let outcomes = outcomes_in(reaction);
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    outcomes[0].1.clone()
}

pub fn refused(refusal: Refusal) -> Outcome {
    Outcome::Refused(refusal)
}

pub fn start_in(reaction: &Reaction) -> programs::StartRequest {
    match reaction.acts.as_slice() {
        [Act::Start(request)] => request.clone(),
        acts => panic!("{acts:?}"),
    }
}

pub fn terminal_started_in(reaction: &Reaction) -> TerminalNumber {
    TerminalNumber(start_in(reaction).terminal.0)
}

pub fn line_started_in(reaction: &Reaction) -> String {
    match start_in(reaction).wanted {
        Wanted::Agent(command) => [vec![command.program], command.arguments]
            .concat()
            .join(" "),
        Wanted::DrawerShell => "the shell of a drawer".to_owned(),
    }
}

pub fn record(id: Option<&str>, status: Status, count: u64) -> StatusRecord {
    StatusRecord {
        id: id.map(str::to_owned),
        status,
        kind: None,
        progress: None,
        app: None,
        title: None,
        message: None,
        count_at_the_last_report: count,
        count_at_the_present_status: count,
    }
}

pub fn blocked(id: Option<&str>, kind: BlockedBy, count: u64) -> StatusRecord {
    StatusRecord {
        kind: Some(kind),
        ..record(id, Status::Blocked, count)
    }
}

pub fn secret_of(terminal: TerminalNumber) -> String {
    format!("the secret of {}", terminal.0)
}

impl Holder {
    pub fn with(tabs: Tabs) -> Self {
        Self {
            tabs,
            now: Instant::now(),
            requests: 0,
        }
    }

    pub fn without_a_tab() -> Self {
        Self::with(Tabs::default())
    }

    pub fn with_tabs_named(names: &[&str]) -> (Self, Vec<TabNumber>) {
        let mut holder = Self::without_a_tab();
        let numbers = names
            .iter()
            .map(|name| {
                let tab = holder.opens(opening_with("claude"));
                holder.asks(TabChange::Name {
                    tab,
                    name: (*name).to_owned(),
                });
                tab
            })
            .collect();
        (holder, numbers)
    }

    pub fn with_a_tab() -> (Self, Tab) {
        Self::with_a_tab_of(claude_that_can_resume())
    }

    pub fn with_a_tab_of(opening: Opening) -> (Self, Tab) {
        let mut holder = Self::without_a_tab();
        let number = holder.opens(opening);
        let tab = holder.tab(number);
        (holder, tab)
    }

    pub fn with_an_open_drawer() -> (Self, Tab) {
        let (mut holder, tab) = Self::with_a_tab();
        holder.opens_the_drawer(tab.number);
        let tab = holder.tab(tab.number);
        (holder, tab)
    }

    pub fn time_passes(&mut self, time: Duration) -> Reaction {
        self.now += time;
        self.tabs.time_passed(self.now)
    }

    fn next_request(&mut self) -> RequestNumber {
        self.requests += 1;
        RequestNumber(self.requests)
    }

    pub fn is_asked_by(&mut self, by: ConnectionNumber, change: TabChange) -> Reaction {
        let request = self.next_request();
        let message = ChangeTabs { request, change };
        self.tabs
            .change((Sent { by, message }, Path::new(HOME)), |_| false)
    }

    pub fn asks(&mut self, change: TabChange) -> Reaction {
        self.is_asked_by(VIEWER, change)
    }

    pub fn is_asked_to_start_by(
        &mut self,
        by: ConnectionNumber,
        terminal: TerminalNumber,
    ) -> Reaction {
        let message = Start {
            request: self.next_request(),
            terminal,
            room: ROOM,
        };
        self.tabs.start(Sent { by, message })
    }

    pub fn asks_to_start(&mut self, terminal: TerminalNumber) -> Reaction {
        self.is_asked_to_start_by(VIEWER, terminal)
    }

    pub fn is_asked_for_the_quick_shell_by(&mut self, by: ConnectionNumber) -> Reaction {
        let message = OpenQuickTerminal {
            request: self.next_request(),
            room: ROOM,
        };
        self.tabs.open_the_quick_shell(Sent { by, message })
    }

    pub fn opens_the_quick_shell(&mut self) -> TerminalNumber {
        let terminal = terminal_started_in(&self.is_asked_for_the_quick_shell_by(VIEWER));
        self.runs(terminal);
        terminal
    }

    pub fn runs(&mut self, terminal: TerminalNumber) -> Reaction {
        self.tabs.begun(terminal, Some(secret_of(terminal)));
        let runs = Happened::Runs {
            terminal: programs::TerminalNumber(terminal.0),
            process: 4_321,
        };
        self.tabs.happened(&runs, self.now)
    }

    pub fn starts(&mut self, terminal: TerminalNumber) -> String {
        let reaction = self.asks_to_start(terminal);
        self.runs(terminal);
        line_started_in(&reaction)
    }

    pub fn ends(&mut self, terminal: TerminalNumber, end: programs::End) -> Reaction {
        let ended = Happened::Ended {
            terminal: programs::TerminalNumber(terminal.0),
            end,
        };
        self.tabs.happened(&ended, self.now)
    }

    pub fn opens(&mut self, opening: Opening) -> TabNumber {
        let reaction = self.asks(TabChange::Open(opening));
        match outcome_in(&self.runs(terminal_started_in(&reaction))) {
            Outcome::AcceptedWithTab(tab) => tab,
            outcome @ (Outcome::Accepted
            | Outcome::AcceptedWithTerminal(_)
            | Outcome::Refused(_)) => panic!("{outcome:?}"),
        }
    }

    pub fn opens_the_drawer(&mut self, tab: TabNumber) -> TerminalNumber {
        let reaction = self.asks(TabChange::OpenDrawer { tab, room: ROOM });
        let terminal = terminal_started_in(&reaction);
        self.runs(terminal);
        terminal
    }

    pub fn tab(&self, number: TabNumber) -> Tab {
        self.tabs
            .list()
            .into_iter()
            .find(|tab| tab.number == number)
            .unwrap()
    }

    pub fn name_of(&self, number: TabNumber) -> String {
        self.tab(number).name
    }

    pub fn names(&self) -> Vec<String> {
        self.tabs.list().into_iter().map(|tab| tab.name).collect()
    }

    pub fn reports(&mut self, terminal: TerminalNumber, records: &[StatusRecord]) -> Reaction {
        self.tabs.records_are((terminal, records), self.now)
    }

    pub fn is_told_the_prompt(
        &mut self,
        (secret, session): (&str, &str),
        prompt: Option<Prompt>,
    ) -> Reaction {
        let message = Session {
            request: self.next_request(),
            secret: Secret::new(secret.to_owned()),
            session: session.to_owned(),
            prompt,
        };
        let sent = Sent {
            by: REPORTER,
            message,
        };
        self.tabs.session_is(sent, Path::new(HOME))
    }

    pub fn is_told_the_session(&mut self, secret: &str, session: &str) -> Reaction {
        self.is_told_the_prompt((secret, session), Some(prompt("")))
    }

    pub fn agent_begins_the_conversation(&mut self, terminal: TerminalNumber, session: &str) {
        let reaction = self.is_told_the_prompt((&secret_of(terminal), session), None);
        assert_eq!(outcome_in(&reaction), Outcome::Accepted);
    }

    pub fn agent_reports_the_prompt(
        &mut self,
        terminal: TerminalNumber,
        (session, prompt): (&str, Prompt),
    ) -> Reaction {
        let reaction = self.is_told_the_prompt((&secret_of(terminal), session), Some(prompt));
        assert_eq!(outcome_in(&reaction), Outcome::Accepted);
        reaction
    }

    pub fn is_told_the_texts(
        &mut self,
        secret: &str,
        texts: (Option<&str>, Option<&str>),
    ) -> Reaction {
        let message = Tell {
            request: self.next_request(),
            secret: Secret::new(secret.to_owned()),
            asked: texts.0.map(str::to_owned),
            place: texts.1.map(str::to_owned),
        };
        self.tabs.texts_are_told(Sent {
            by: REPORTER,
            message,
        })
    }

    pub fn program_tells(
        &mut self,
        terminal: TerminalNumber,
        texts: (Option<&str>, Option<&str>),
    ) -> Reaction {
        let reaction = self.is_told_the_texts(&secret_of(terminal), texts);
        assert_eq!(outcome_in(&reaction), Outcome::Accepted);
        reaction
    }

    pub fn name_and_place_of(&self, number: TabNumber) -> [String; 2] {
        let tab = self.tab(number);
        [tab.name, tab.place]
    }

    pub fn agent_reports_the_session(&mut self, terminal: TerminalNumber, session: &str) {
        let reaction = self.is_told_the_session(&secret_of(terminal), session);
        assert_eq!(outcome_in(&reaction), Outcome::Accepted);
    }

    pub fn session_of(&self, number: TabNumber) -> Option<String> {
        self.tabs
            .records(Vec::new())
            .tabs
            .into_iter()
            .find(|tab| tab.number == number.0)
            .unwrap()
            .session
    }

    pub fn is_told_what_is_looked_at_by(
        &mut self,
        by: ConnectionNumber,
        message: Looking,
    ) -> Reaction {
        self.tabs.looking(Sent { by, message }, self.now)
    }

    pub fn viewer_shows(&mut self, tab: Option<TabNumber>, is_in_front: bool) -> Reaction {
        self.is_told_what_is_looked_at_by(VIEWER, Looking { tab, is_in_front })
    }

    pub fn sees_the_title(&mut self, terminal: TerminalNumber, title: &str) -> Reaction {
        self.tabs.title_is(terminal, title)
    }

    pub fn is_told_to_end(&mut self) -> Reaction {
        self.tabs.holder_is_told_to_end(self.now)
    }

    pub fn fails_to_start(&mut self, terminal: TerminalNumber, failure: StartFailure) -> Reaction {
        self.tabs.start_failed(terminal, failure)
    }

    pub fn next_holder(&self) -> Self {
        Self::with(Tabs::after_the_last_holder(self.tabs.records(Vec::new())))
    }
}
