#![cfg(test)]
#![cfg(unix)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use hanji_holder::programs::{self, Happened, Wanted};
use hanji_holder::records::Records;
use hanji_holder::tabs::{self, ConnectionNumber, Reaction, Saving, Sent, StartFailure, Tabs};
use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::{RequestNumber, Room, Size, TabNumber, TerminalNumber};
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, TabChange};
use hanji_protocol::terminal::{State as StateOfATerminal, Status, StatusRecord};
use hanji_protocol::viewer::{Looking, Prompt, Secret, Session, Start};
use serde::Deserialize;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const NONE: &str = "none";
const FIRST_VIEWER: ConnectionNumber = ConnectionNumber(1);
const SECOND_VIEWER: ConnectionNumber = ConnectionNumber(2);
const REPORTER: ConnectionNumber = ConnectionNumber(3);
const UNTIL_A_TAB_IS_LOOKED_AT: Duration = Duration::from_secs(1);
const FAILURE_AT_THE_START: Duration = Duration::from_secs(1);
const FAILURE_AFTER_THE_START: Duration = Duration::from_secs(3);
const ROOM: Room = Room {
    size: Size {
        columns: 200,
        rows: 50,
    },
    width_of_a_cell: 8,
    height_of_a_cell: 16,
};

const PROMPT_THAT_SAYS_NOTHING: Prompt = Prompt {
    text: String::new(),
    folder: None,
};

const TABS: Model = Model {
    file: "tabs.qnt",
    replay,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelDrawer {
    life: String,
    is_starting: bool,
    is_open: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelTab {
    number: Number,
    condition: String,
    is_starting: bool,
    session: String,
    status: String,
    was_seen: bool,
    drawer: ModelDrawer,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelTerminal {
    tab: Number,
    is_drawer: bool,
}

#[derive(Deserialize)]
struct Set<Item> {
    #[serde(rename = "#set")]
    items: Vec<Item>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelHolder {
    is_running: bool,
    tabs: Vec<ModelTab>,
    openings: Vec<ModelTab>,
    ending: Set<ModelTerminal>,
    closing: Set<Number>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Act {
    #[serde(rename = "act")]
    name: String,
    tab: Number,
    is_drawer: bool,
    place: Number,
    is_so: bool,
    command_runs: bool,
    text: String,
    result: String,
    starts: Number,
    continues: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Shown {
    number: u64,
    agent: &'static str,
    drawer: Option<(&'static str, bool)>,
    session: String,
    was_seen: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct Told {
    result: String,
    starts: i32,
    continues: String,
    is_saved_before_the_answer: bool,
    closed: BTreeSet<ModelTerminal>,
}

struct Replayed {
    tabs: Tabs,
    saved: Records,
    now: Instant,
    requests: u64,
    terminals: BTreeMap<ModelTerminal, TerminalNumber>,
    starts_of_drawers: BTreeMap<Number, Instant>,
    changes_of_the_status: BTreeMap<Number, u64>,
}

fn number_of(tab: Number) -> TabNumber {
    TabNumber(u64::try_from(tab.0).unwrap())
}

fn agent_of(tab: Number) -> ModelTerminal {
    ModelTerminal {
        tab,
        is_drawer: false,
    }
}

fn drawer_of(tab: Number) -> ModelTerminal {
    ModelTerminal {
        tab,
        is_drawer: true,
    }
}

fn command(program: &str, arguments: &[&str]) -> Command {
    Command {
        program: program.to_owned(),
        arguments: arguments.iter().map(|one| (*one).to_owned()).collect(),
    }
}

fn opening(only_when_there_is_none: bool) -> Opening {
    Opening {
        folder: "~/work".to_owned(),
        start: command("claude", &[]),
        resume: Some(command("claude", &["--resume", "{session}"])),
        room: ROOM,
        only_when_there_is_none,
    }
}

fn secret_of(terminal: TerminalNumber) -> String {
    format!("the secret of {}", terminal.0)
}

fn reported(status: Status, count: u64) -> StatusRecord {
    StatusRecord {
        id: None,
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

fn word_of(state: StateOfATerminal) -> &'static str {
    match state {
        StateOfATerminal::NotStarted => "off",
        StateOfATerminal::Starting => "starting",
        StateOfATerminal::Running => "running",
        StateOfATerminal::Ended(_) => "ended",
    }
}

fn agent_in_the_model(tab: &ModelTab) -> &'static str {
    match (tab.is_starting, tab.condition.as_str()) {
        (true, _) => "starting",
        (false, "off") => "off",
        (false, "running") => "running",
        (false, "ended") => "ended",
        (false, condition) => panic!("the model has the condition {condition}"),
    }
}

fn drawer_in_the_model(drawer: &ModelDrawer) -> Option<(&'static str, bool)> {
    let state = match (drawer.life.as_str(), drawer.is_starting) {
        ("running", false) => "running",
        ("failed", false) => "ended",
        ("running" | "failed", true) => "starting",
        ("none" | "notStarted", _) => return None,
        (life, _) => panic!("the model has the life {life}"),
    };
    Some((state, drawer.is_open))
}

fn shown_in_the_model(tab: &ModelTab) -> Shown {
    Shown {
        number: number_of(tab.number).0,
        agent: agent_in_the_model(tab),
        drawer: drawer_in_the_model(&tab.drawer),
        session: tab.session.clone(),
        was_seen: tab.was_seen,
    }
}

fn told_in_the_model(act: &Act, holders: (&ModelHolder, &ModelHolder)) -> Told {
    let (before, after) = holders;
    let ending: BTreeSet<ModelTerminal> = before.ending.items.iter().copied().collect();
    let closed = after
        .ending
        .items
        .iter()
        .copied()
        .filter(|terminal| !ending.contains(terminal))
        .collect();
    Told {
        result: act.result.clone(),
        starts: act.starts.0,
        continues: act.continues.clone(),
        is_saved_before_the_answer: act.name == "close"
            && after.closing.items.contains(&act.tab)
            && !before.closing.items.contains(&act.tab),
        closed,
    }
}

fn session_that_goes_on(wanted: &Wanted) -> String {
    match wanted {
        Wanted::Agent(command) => command
            .arguments
            .last()
            .cloned()
            .unwrap_or_else(|| NONE.to_owned()),
        Wanted::DrawerShell => NONE.to_owned(),
    }
}

fn result_of(reaction: &Reaction) -> String {
    match reaction
        .answers
        .iter()
        .map(|answered| &answered.answer.outcome)
        .next_back()
    {
        None => "waits".to_owned(),
        Some(
            Outcome::Accepted | Outcome::AcceptedWithTab(_) | Outcome::AcceptedWithTerminal(_),
        ) => "accepted".to_owned(),
        Some(Outcome::Refused(refusal)) => refusal.to_string(),
    }
}

fn is_a_request(act: &Act) -> bool {
    matches!(
        act.name.as_str(),
        "open"
            | "close"
            | "move"
            | "start"
            | "openTheDrawer"
            | "closeTheDrawer"
            | "reportTheSession"
            | "beginAConversation"
            | "reportWithAnotherSecret"
    )
}

impl Replayed {
    fn new() -> Self {
        Self {
            tabs: Tabs::default(),
            saved: Records::default(),
            now: Instant::now(),
            requests: 0,
            terminals: BTreeMap::new(),
            starts_of_drawers: BTreeMap::new(),
            changes_of_the_status: BTreeMap::new(),
        }
    }

    fn next_request(&mut self) -> RequestNumber {
        self.requests += 1;
        RequestNumber(self.requests)
    }

    fn ask(&mut self, change: TabChange, command_runs: bool) -> Reaction {
        let message = ChangeTabs {
            request: self.next_request(),
            change,
        };
        let sent = Sent {
            by: FIRST_VIEWER,
            message,
        };
        self.tabs.change((sent, Path::new("/")), |_| command_runs)
    }

    fn start(&mut self, terminal: ModelTerminal) -> Reaction {
        let message = Start {
            request: self.next_request(),
            terminal: self.terminals[&terminal],
            room: ROOM,
        };
        self.tabs.start(Sent {
            by: FIRST_VIEWER,
            message,
        })
    }

    fn report_the_session(
        &mut self,
        (secret, session): (String, &str),
        prompt: Option<Prompt>,
    ) -> Reaction {
        let message = Session {
            request: self.next_request(),
            secret: Secret::new(secret),
            session: session.to_owned(),
            prompt,
        };
        let sent = Sent {
            by: REPORTER,
            message,
        };
        self.tabs.session_is(sent, Path::new("/"))
    }

    fn runs(&mut self, terminal: ModelTerminal) -> Reaction {
        let number = self.terminals[&terminal];
        if terminal.is_drawer {
            self.starts_of_drawers.insert(terminal.tab, self.now);
        } else {
            self.tabs.begun(number, Some(secret_of(number)));
        }
        let runs = Happened::Runs {
            terminal: programs::TerminalNumber(number.0),
            process: 4_321,
        };
        self.tabs.happened(&runs, self.now)
    }

    fn ends(&mut self, terminal: ModelTerminal, step: (i32, Instant)) -> Reaction {
        let (status, now) = step;
        let ended = Happened::Ended {
            terminal: programs::TerminalNumber(self.terminals[&terminal].0),
            end: programs::End::Status(status),
        };
        self.tabs.happened(&ended, now)
    }

    fn end_the_agent(&mut self, act: &Act, before: &ModelTab) -> Reaction {
        let reaction = self.ends(agent_of(act.tab), (i32::from(!act.is_so), self.now));
        if before.status != "done" {
            let nothing = (self.terminals[&agent_of(act.tab)], &[][..]);
            drop(self.tabs.records_are(nothing, self.now));
        }
        reaction
    }

    fn end_the_shell(&mut self, act: &Act) -> Reaction {
        let after_the_start = if act.is_so {
            FAILURE_AT_THE_START
        } else {
            FAILURE_AFTER_THE_START
        };
        let ended_at = self.starts_of_drawers[&act.tab] + after_the_start;
        self.ends(drawer_of(act.tab), (1, ended_at))
    }

    fn report(&mut self, act: &Act, before: &ModelTab) -> Reaction {
        let count = self.changes_of_the_status.entry(act.tab).or_default();
        *count += u64::from(before.status != act.text);
        let status = match act.text.as_str() {
            "working" => Status::Working,
            "done" => Status::Done,
            text => panic!("the model reports {text}"),
        };
        let records = [reported(status, *count)];
        let terminal = self.terminals[&agent_of(act.tab)];
        self.tabs.records_are((terminal, &records), self.now)
    }

    fn look(&mut self, act: &Act) -> Reaction {
        let message = Looking {
            tab: (act.tab.0 != 0).then(|| number_of(act.tab)),
            is_in_front: true,
        };
        let by = if act.text == "first" {
            FIRST_VIEWER
        } else {
            SECOND_VIEWER
        };
        drop(self.tabs.looking(Sent { by, message }, self.now));
        self.now += UNTIL_A_TAB_IS_LOOKED_AT;
        self.tabs.time_passed(self.now)
    }

    fn start_the_next_holder(&mut self) -> Reaction {
        self.tabs = Tabs::after_the_last_holder(self.saved.clone());
        self.terminals = self
            .tabs
            .list()
            .iter()
            .map(|tab| {
                let number = Number(i32::try_from(tab.number.0).unwrap());
                (agent_of(number), tab.agent)
            })
            .collect();
        Reaction::default()
    }

    fn take_a_request(&mut self, act: &Act) -> Reaction {
        let tab = number_of(act.tab);
        match act.name.as_str() {
            "open" => self.ask(TabChange::Open(opening(act.is_so)), false),
            "close" => {
                let is_confirmed = act.is_so;
                self.ask(TabChange::Close { tab, is_confirmed }, act.command_runs)
            }
            "move" => {
                let place_from_1 = u32::try_from(act.place.0).unwrap();
                self.ask(TabChange::Move { tab, place_from_1 }, false)
            }
            "openTheDrawer" => self.ask(TabChange::OpenDrawer { tab, room: ROOM }, false),
            "closeTheDrawer" => self.ask(TabChange::CloseDrawer { tab }, false),
            "start" => self.start(ModelTerminal {
                tab: act.tab,
                is_drawer: act.is_drawer,
            }),
            "reportTheSession" => {
                let secret = secret_of(self.terminals[&agent_of(act.tab)]);
                self.report_the_session((secret, &act.text), Some(PROMPT_THAT_SAYS_NOTHING))
            }
            "beginAConversation" => {
                let secret = secret_of(self.terminals[&agent_of(act.tab)]);
                self.report_the_session((secret, "of-a-conversation-that-holds-nothing"), None)
            }
            "reportWithAnotherSecret" => {
                let told = ("another secret".to_owned(), act.text.as_str());
                self.report_the_session(told, Some(PROMPT_THAT_SAYS_NOTHING))
            }
            act => panic!("the replay has no request {act}"),
        }
    }

    fn take(&mut self, act: &Act, before: &ModelHolder) -> Reaction {
        let terminal = ModelTerminal {
            tab: act.tab,
            is_drawer: act.is_drawer,
        };
        let tab = before.tabs.iter().find(|tab| tab.number == act.tab);
        match act.name.as_str() {
            "succeed" => self.runs(terminal),
            "giveUp" => self
                .tabs
                .start_failed(self.terminals[&terminal], StartFailure::NoTerminal),
            "endTheAgent" => self.end_the_agent(act, tab.unwrap()),
            "endTheShell" => self.end_the_shell(act),
            "go" => {
                let known = self.terminals.contains_key(&terminal);
                if known && tab.is_none() {
                    self.ends(terminal, (0, self.now))
                } else {
                    Reaction::default()
                }
            }
            "report" => self.report(act, tab.unwrap()),
            "look" => self.look(act),
            "save" => {
                self.saved = self.tabs.records(Vec::new());
                Reaction::default()
            }
            "endTheHolder" => Reaction::default(),
            "startTheHolder" => self.start_the_next_holder(),
            _ => self.take_a_request(act),
        }
    }

    fn note_the_terminals_that_start(&mut self, reaction: &Reaction, asked: (&Act, Number)) {
        let (act, opened) = asked;
        for act_of_the_holder in &reaction.acts {
            if let tabs::Act::Start(request) = act_of_the_holder {
                let terminal = match (&request.wanted, act.name.as_str()) {
                    (Wanted::DrawerShell, _) => drawer_of(act.tab),
                    (Wanted::Agent(_), "open") => agent_of(opened),
                    (Wanted::Agent(_), _) => agent_of(act.tab),
                };
                self.terminals
                    .insert(terminal, TerminalNumber(request.terminal.0));
            }
        }
    }

    fn told_by(&self, reaction: &Reaction, asked: (&Act, &BTreeSet<ModelTerminal>)) -> Told {
        let (act, programs_that_end) = asked;
        let mut starts = 0;
        let mut continues = NONE.to_owned();
        let mut closed = BTreeSet::new();
        for act_of_the_holder in &reaction.acts {
            match act_of_the_holder {
                tabs::Act::Start(request) => {
                    starts += 1;
                    continues = session_that_goes_on(&request.wanted);
                }
                tabs::Act::Close(number) => closed.extend(
                    self.terminals
                        .iter()
                        .filter(|(_, known)| *known == number)
                        .map(|(terminal, _)| *terminal)
                        .filter(|terminal| programs_that_end.contains(terminal)),
                ),
            }
        }
        Told {
            result: if is_a_request(act) {
                result_of(reaction)
            } else {
                NONE.to_owned()
            },
            starts,
            continues,
            is_saved_before_the_answer: act.name == "close"
                && reaction.saving == Some(Saving::BeforeTheAnswers),
            closed,
        }
    }

    fn shown(&self) -> Vec<Shown> {
        let sessions = self.tabs.records(Vec::new()).tabs;
        self.tabs
            .list()
            .iter()
            .zip(sessions)
            .map(|(tab, kept)| Shown {
                number: tab.number.0,
                agent: word_of(self.tabs.state_of(tab.agent).unwrap()),
                drawer: tab.drawer.map(|drawer| {
                    let state = self.tabs.state_of(drawer).unwrap();
                    (word_of(state), tab.drawer_is_open)
                }),
                session: kept.session.unwrap_or_else(|| NONE.to_owned()),
                was_seen: tab.last_report_was_seen,
            })
            .collect()
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    let mut replayed = Replayed::new();
    for (index, pair) in states.windows(2).enumerate() {
        let act: Act = pair[1].read("last");
        let (before, after): (ModelHolder, ModelHolder) =
            (pair[0].read("holder"), pair[1].read("holder"));
        let reaction = replayed.take(&act, &before);
        let opened = after.openings.last().map_or(Number(0), |tab| tab.number);
        replayed.note_the_terminals_that_start(&reaction, (&act, opened));
        let expected = told_in_the_model(&act, (&before, &after));
        let told = replayed.told_by(&reaction, (&act, &expected.closed));
        let step = format!("step {} ({} of {:?})", index + 1, act.name, act.tab);
        if told != expected {
            return Err(format!(
                "{step}: the model answers {expected:?}; the holder answers {told:?}"
            ));
        }
        let expected: Vec<Shown> = after.tabs.iter().map(shown_in_the_model).collect();
        let shown = if after.is_running {
            replayed.shown()
        } else {
            Vec::new()
        };
        if shown != expected {
            return Err(format!(
                "{step}: the model holds {expected:?}; the holder holds {shown:?}"
            ));
        }
    }
    Ok(())
}

#[test]
fn a_holder_does_with_its_tabs_what_the_model_does() {
    TABS.is_what_the_code_does(
        ("tabsAsBuilt", "step"),
        &[
            "begin",
            "open",
            "close",
            "move",
            "start",
            "openTheDrawer",
            "closeTheDrawer",
            "reportTheSession",
            "beginAConversation",
            "reportWithAnotherSecret",
            "succeed",
            "giveUp",
            "endTheAgent",
            "go",
            "report",
            "look",
            "save",
            "endTheHolder",
            "startTheHolder",
        ],
    );
}

#[test]
fn a_holder_does_with_its_drawers_what_the_model_does() {
    TABS.is_what_the_code_does(
        ("tabsAsBuilt", "stepOfTheDrawers"),
        &[
            "open",
            "start",
            "openTheDrawer",
            "closeTheDrawer",
            "succeed",
            "giveUp",
            "endTheShell",
        ],
    );
}

#[test]
fn a_holder_does_not_do_what_a_model_without_a_safeguard_does() {
    TABS.is_not_what_the_code_does_in(&[
        "closingThatDoesNotAsk",
        "firstTabThatIsNotLookedFor",
        "sessionThatTwoTabsKeep",
        "answerBeforeTheSaving",
        "startThatIsBegunTwice",
    ]);
}
