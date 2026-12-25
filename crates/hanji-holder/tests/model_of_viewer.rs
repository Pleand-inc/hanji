#![cfg(test)]

use std::collections::{BTreeMap, VecDeque};
use std::env;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::panic;
use std::path::{Path, PathBuf};
use std::process;
use std::time::Instant;

use hanji_holder::programs::{self, Happened};
use hanji_holder::records::SystemDisk;
use hanji_holder::serving::{Going, Holder, Limits, Settings};
use hanji_holder::tabs::ConnectionNumber;
use hanji_protocol::answer::{Answer, Outcome};
use hanji_protocol::first::FirstMessage;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{
    RequestNumber, Room, SequenceNumber, Size, TabNumber, TerminalNumber,
};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::row::{Cell, Row};
use hanji_protocol::screen::Screen;
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, Tab, TabChange};
use hanji_protocol::versions::SPOKEN;
use hanji_protocol::viewer::{FromViewer, Input, InputSource, Show, Shown, Taken};
use rustix::process::getuid;
use serde::Deserialize;
use serde::de::IgnoredAny;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const TAB: TabNumber = TabNumber(1);
const AGENT: TerminalNumber = TerminalNumber(1);
const DRAWER: TerminalNumber = TerminalNumber(2);
const TAB_OF_THE_OTHER_VIEWER: TabNumber = TabNumber(2);
const AGENT_OF_THE_OTHER_VIEWER: TerminalNumber = TerminalNumber(3);
const PROGRAM: &str = "true";
const BYTES_READ_AT_ONCE: usize = 4_096;
const REQUEST_THAT_THE_MODEL_LEAVES_OUT: RequestNumber = RequestNumber(1_000);
const PROCESS_THAT_NOBODY_STARTED: i32 = 0;
const MOST_SCREENS_ON_THEIR_WAY: i32 = 2;
const MOST_FOLDERS: u32 = 10_000;
const ROOM: Room = Room {
    size: Size {
        columns: 10,
        rows: 2,
    },
    width_of_a_cell: 8,
    height_of_a_cell: 16,
};

const VIEWER: Model = Model {
    file: "viewer.qnt",
    replay,
};

const VIEWER_THAT_COMES_TO_REST: Model = Model {
    file: "viewer.qnt",
    replay: replay_to_a_rest,
};

#[derive(Deserialize)]
struct Map<Value> {
    #[serde(rename = "#map")]
    pairs: Vec<(Number, Value)>,
}

#[derive(Deserialize)]
struct ModelRow {
    change: Number,
}

#[derive(Deserialize)]
struct ModelAnswer {
    request: Number,
}

#[derive(Deserialize)]
struct ModelScreen {
    rows: Map<Number>,
}

#[derive(Deserialize)]
#[serde(tag = "tag", content = "value")]
enum ModelMessage {
    Screen(ModelScreen),
    Changed(Number),
    Answered(ModelAnswer),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelHolder {
    rows: Map<ModelRow>,
    number: Number,
    sent: Number,
    owes_a_screen: bool,
    screens_on_their_way: Number,
    owes_the_list: bool,
    answers_held_for_the_disk: Vec<IgnoredAny>,
    answers: Vec<IgnoredAny>,
    typed: Number,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelViewer {
    is_attached: bool,
    rows: Map<Number>,
    requests: Number,
    inputs: Number,
}

struct ModelState {
    holder: ModelHolder,
    viewer: ModelViewer,
    to_the_viewer: Vec<ModelMessage>,
    to_the_holder: Vec<IgnoredAny>,
}

#[derive(Debug)]
enum Act {
    Attach,
    BreakTheConnection,
    ChangeARow(Number),
    Send,
    Arrive,
    Ask(Number),
    TypeAKey,
    TakeUp,
    SettleTheDisk,
}

enum FromTheViewer {
    Taken(SequenceNumber),
    Asked(Number),
    Typed,
}

#[derive(Clone, PartialEq, Eq)]
struct ShownTab {
    name: String,
    drawer_is_open: bool,
}

struct OtherViewer {
    stream: UnixStream,
    came: Vec<u8>,
    requests: u64,
}

struct World {
    folder: PathBuf,
    holder: Holder,
    other: OtherViewer,
    tab_after_each_change: Vec<ShownTab>,
    ends_that_nobody_reads: Vec<UnixStream>,
    viewer: Option<ConnectionNumber>,
    to_the_viewer: VecDeque<FromHolder>,
    to_the_holder: VecDeque<FromTheViewer>,
    rows: BTreeMap<i32, i32>,
    sequence: Option<SequenceNumber>,
    refused_inputs: i32,
}

fn in_a_map(pairs: &Map<Number>) -> BTreeMap<i32, i32> {
    pairs
        .pairs
        .iter()
        .map(|(place, text)| (place.0, text.0))
        .collect()
}

fn changed_places(before: &ModelHolder, after: &ModelHolder) -> Vec<Number> {
    before
        .rows
        .pairs
        .iter()
        .zip(&after.rows.pairs)
        .filter(|((_, before), (_, after))| before.change != after.change)
        .map(|((place, _), _)| *place)
        .collect()
}

fn letter_in(cell: Cell) -> Option<char> {
    match cell {
        Cell::OneCell(letter) | Cell::FirstOfTwo(letter) => Some(letter),
        Cell::Empty | Cell::SecondOfTwo => None,
    }
}

fn text_of(row: &Row) -> i32 {
    let letters: String = row
        .stretches
        .iter()
        .flat_map(|stretch| &stretch.cells)
        .filter_map(|cell| letter_in(*cell))
        .collect();
    match letters.trim() {
        "" => 0,
        number => number.parse().unwrap(),
    }
}

fn rows_in(screen: &Screen) -> BTreeMap<i32, i32> {
    screen
        .rows
        .iter()
        .map(|changed| (i32::from(changed.place) + 1, text_of(&changed.row)))
        .collect()
}

fn request_of(number: Number) -> RequestNumber {
    RequestNumber(u64::try_from(number.0).unwrap())
}

fn tab_in(tabs: &[Tab]) -> Option<ShownTab> {
    tabs.iter()
        .find(|tab| tab.number == TAB)
        .map(|tab| ShownTab {
            name: tab.name.clone(),
            drawer_is_open: tab.drawer_is_open,
        })
}

fn fill(mut stream: &UnixStream) {
    stream.set_nonblocking(true).unwrap();
    for size in [BYTES_READ_AT_ONCE, 1] {
        let bytes = vec![0; size];
        while matches!(stream.write(&bytes), Ok(count) if count > 0) {}
    }
}

fn attach_over(holder: &mut Holder, stream: UnixStream) -> ConnectionNumber {
    let number = holder.channel_opened(stream).unwrap();
    let first = FirstMessage {
        versions: SPOKEN,
        purpose: Purpose::Attach,
        version_of_the_program: "0.1.0".to_owned(),
    };
    holder.welcome(number, &first);
    number
}

fn new_folder() -> PathBuf {
    let temporary = fs::canonicalize(env::temp_dir()).unwrap();
    (0..MOST_FOLDERS)
        .map(|number| temporary.join(format!("hm-{}-{number}", process::id())))
        .find(|folder| fs::create_dir(folder).is_ok())
        .unwrap()
}

fn holder_in(folder: &Path) -> Holder {
    let settings = Settings {
        user: getuid().as_raw(),
        home: folder.to_owned(),
        folder: folder.join("held"),
        log: folder.join("holder.log"),
        helper: "/usr/bin/true".into(),
        environment: BTreeMap::new(),
        caffeinate: folder.join("caffeinate"),
        ps: "/bin/ps".into(),
        spoken: SPOKEN,
        limits: Limits::default(),
        clock: Instant::now,
        ends_with_its_input: false,
        words: Vec::new(),
    };
    let holder = Holder::begin(settings, SystemDisk)
        .unwrap_or_else(|failure| panic!("no holder began: {failure}"));
    drop(panic::take_hook());
    holder
}

impl ModelState {
    fn read(state: &State) -> Self {
        Self {
            holder: state.read("holder"),
            viewer: state.read("viewer"),
            to_the_viewer: state.read("toTheViewer"),
            to_the_holder: state.read("toTheHolder"),
        }
    }

    fn count_of_the_held_answers(&self) -> usize {
        self.holder.answers_held_for_the_disk.len()
    }

    fn owes_nothing(&self) -> bool {
        let owes_a_screen = self.holder.owes_a_screen || self.holder.number > self.holder.sent;
        let may_send_a_screen = self.holder.screens_on_their_way.0 < MOST_SCREENS_ON_THEIR_WAY;
        !self.holder.owes_the_list
            && self.holder.answers.is_empty()
            && !(owes_a_screen && may_send_a_screen)
    }

    fn act_that_led_to(&self, after: &Self) -> Act {
        if self.viewer.is_attached != after.viewer.is_attached {
            return if after.viewer.is_attached {
                Act::Attach
            } else {
                Act::BreakTheConnection
            };
        }
        if let [place] = changed_places(&self.holder, &after.holder)[..] {
            return Act::ChangeARow(place);
        }
        if after.to_the_viewer.len() > self.to_the_viewer.len() {
            return Act::Send;
        }
        if after.to_the_viewer.len() < self.to_the_viewer.len() {
            return Act::Arrive;
        }
        if after.viewer.requests > self.viewer.requests {
            return Act::Ask(after.viewer.requests);
        }
        if after.viewer.inputs > self.viewer.inputs {
            return Act::TypeAKey;
        }
        if after.count_of_the_held_answers() < self.count_of_the_held_answers() {
            return Act::SettleTheDisk;
        }
        assert!(
            after.to_the_holder.len() < self.to_the_holder.len(),
            "no act leads from one state of the trace to the next"
        );
        Act::TakeUp
    }
}

impl OtherViewer {
    fn of(holder: &mut Holder) -> Self {
        let (end_of_the_holder, stream) = UnixStream::pair().unwrap();
        stream.set_nonblocking(true).unwrap();
        attach_over(holder, end_of_the_holder);
        Self {
            stream,
            came: Vec::new(),
            requests: 0,
        }
    }

    fn change_the_records_and_not_the_list(&mut self) {
        let name = if self.requests.is_multiple_of(2) {
            PROGRAM
        } else {
            ""
        };
        self.requests += 1;
        let message = FromViewer::ChangeTabs(ChangeTabs {
            request: RequestNumber(self.requests),
            change: TabChange::Name {
                tab: TAB_OF_THE_OTHER_VIEWER,
                name: name.to_owned(),
            },
        });
        self.stream.write_all(&message.to_bytes().unwrap()).unwrap();
    }

    fn read(&mut self) {
        let mut bytes = [0; BYTES_READ_AT_ONCE];
        loop {
            match self.stream.read(&mut bytes) {
                Ok(0) => panic!("the holder closed the connection of the other viewer"),
                Ok(count) => self.came.extend(&bytes[..count]),
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => return,
                Err(cause) => panic!("the other viewer does not hear the holder: {cause}"),
            }
        }
    }

    fn is_answered(&mut self) -> bool {
        self.read();
        while let Some((message, rest)) = message_at_the_start(&self.came).unwrap() {
            let said = FromHolder::read(message).unwrap();
            let rest = rest.to_vec();
            self.came = rest;
            if let FromHolder::Answer(answer) = said {
                let accepted = Answer {
                    request: RequestNumber(self.requests),
                    outcome: Outcome::Accepted,
                };
                assert_eq!(answer, accepted);
                return true;
            }
        }
        false
    }
}

impl World {
    fn new() -> Self {
        let folder = new_folder();
        let mut holder = holder_in(&folder);
        let mut world = Self {
            other: OtherViewer::of(&mut holder),
            holder,
            folder,
            tab_after_each_change: vec![ShownTab {
                name: PROGRAM.to_owned(),
                drawer_is_open: true,
            }],
            ends_that_nobody_reads: Vec::new(),
            viewer: None,
            to_the_viewer: VecDeque::new(),
            to_the_holder: VecDeque::new(),
            rows: BTreeMap::from([(1, 0), (2, 0)]),
            sequence: None,
            refused_inputs: 0,
        };
        world.open_the_tabs();
        world
    }

    fn end(self) {
        self.holder.end(0);
        fs::remove_dir_all(self.folder).unwrap();
    }

    fn connect_a_viewer_that_a_turn_sends_nothing(&mut self) -> ConnectionNumber {
        let (end_of_the_holder, end_of_the_viewer) = UnixStream::pair().unwrap();
        fill(&end_of_the_holder);
        self.ends_that_nobody_reads.push(end_of_the_viewer);
        attach_over(&mut self.holder, end_of_the_holder)
    }

    fn disconnect(&mut self, viewer: ConnectionNumber) {
        self.holder.connection_ended(viewer);
        self.ends_that_nobody_reads.clear();
    }

    fn change_the_tabs(&mut self, by: ConnectionNumber, asked: (RequestNumber, TabChange)) {
        let (request, change) = asked;
        let message = FromViewer::ChangeTabs(ChangeTabs { request, change });
        self.holder.take_counted(message, by);
    }

    fn its_program_runs(&mut self, terminal: TerminalNumber) {
        self.holder.take_what_happened(&Happened::Runs {
            terminal: programs::TerminalNumber(terminal.0),
            process: PROCESS_THAT_NOBODY_STARTED,
        });
    }

    fn first_list_for(&mut self, viewer: ConnectionNumber) -> Vec<Tab> {
        while let Some(said) = self.next_message_for(viewer) {
            if let FromHolder::Tabs(tabs) = said {
                return tabs;
            }
        }
        panic!("the holder sent no list");
    }

    fn open_the_tabs(&mut self) {
        let opener = self.connect_a_viewer_that_a_turn_sends_nothing();
        let opening = Opening {
            folder: self.folder.to_str().unwrap().to_owned(),
            start: Command {
                program: PROGRAM.to_owned(),
                arguments: Vec::new(),
            },
            resume: None,
            room: ROOM,
            only_when_there_is_none: false,
        };
        let drawer = TabChange::OpenDrawer {
            tab: TAB,
            room: ROOM,
        };
        let changes = [
            (AGENT, TabChange::Open(opening.clone())),
            (DRAWER, drawer),
            (AGENT_OF_THE_OTHER_VIEWER, TabChange::Open(opening)),
        ];
        for (request, (terminal, change)) in (1..).map(RequestNumber).zip(changes) {
            self.change_the_tabs(opener, (request, change));
            self.its_program_runs(terminal);
        }
        let tabs: Vec<_> = self
            .first_list_for(opener)
            .iter()
            .map(|tab| (tab.number, tab.agent, tab.drawer))
            .collect();
        assert_eq!(
            tabs,
            [
                (TAB, AGENT, Some(DRAWER)),
                (TAB_OF_THE_OTHER_VIEWER, AGENT_OF_THE_OTHER_VIEWER, None),
            ]
        );
        self.disconnect(opener);
    }

    fn settle_the_disk(&mut self) {
        self.other.change_the_records_and_not_the_list();
        while !self.other.is_answered() {
            assert_eq!(self.holder.turn().unwrap(), Going::On);
        }
    }

    fn next_message_for(&mut self, viewer: ConnectionNumber) -> Option<FromHolder> {
        let bytes = self.holder.next_message_for(viewer)?;
        let (message, rest) = message_at_the_start(&bytes).unwrap().unwrap();
        assert!(rest.is_empty(), "{rest:?}");
        Some(FromHolder::read(message).unwrap())
    }

    fn next_message_of_the_model(&mut self) -> Result<Option<FromHolder>, String> {
        let Some(viewer) = self.viewer else {
            return Ok(None);
        };
        while let Some(said) = self.next_message_for(viewer) {
            match said {
                FromHolder::InputRefused(_) => self.refused_inputs += 1,
                FromHolder::Terminal(_)
                | FromHolder::Records(_)
                | FromHolder::Answer(Answer {
                    request: REQUEST_THAT_THE_MODEL_LEAVES_OUT,
                    outcome: Outcome::Accepted,
                }) => {}
                FromHolder::Tabs(_) | FromHolder::Screen(_) | FromHolder::Answer(_) => {
                    return Ok(Some(said));
                }
                FromHolder::FirstAnswer(_)
                | FromHolder::Bell(_)
                | FromHolder::Clipboard(_)
                | FromHolder::History(_)
                | FromHolder::SizeRefused(_)
                | FromHolder::Closing(_) => {
                    return Err(format!("the holder says {said:?}"));
                }
            }
        }
        Ok(None)
    }

    fn says_nothing(&mut self) -> Result<(), String> {
        self.next_message_of_the_model()?
            .map_or(Ok(()), |said| Err(format!("the holder also says {said:?}")))
    }

    fn attach(&mut self) {
        let viewer = self.connect_a_viewer_that_a_turn_sends_nothing();
        let show = FromViewer::Show(Show {
            request: REQUEST_THAT_THE_MODEL_LEAVES_OUT,
            terminals: vec![Shown {
                terminal: AGENT,
                room: ROOM,
                since: self.sequence,
            }],
        });
        self.holder.take_counted(show, viewer);
        self.viewer = Some(viewer);
        self.refused_inputs = 0;
    }

    fn break_the_connection(&mut self) {
        let viewer = self.viewer.take().unwrap();
        self.disconnect(viewer);
        self.to_the_viewer.clear();
        self.to_the_holder.clear();
    }

    fn change_a_row(&mut self, place: Number, text: Number) {
        self.holder.take_what_happened(&Happened::Printed {
            terminal: programs::TerminalNumber(AGENT.0),
            bytes: format!("\x1B[{};1H{}", place.0, text.0).into_bytes(),
        });
    }

    fn is_what_the_model_sends(&self, expected: &ModelMessage, said: &FromHolder) -> bool {
        match (expected, said) {
            (ModelMessage::Changed(changes), FromHolder::Tabs(tabs)) => {
                let changes = usize::try_from(changes.0).unwrap();
                tab_in(tabs).as_ref() == self.tab_after_each_change.get(changes)
            }
            (ModelMessage::Answered(expected), FromHolder::Answer(answer)) => {
                *answer
                    == Answer {
                        request: request_of(expected.request),
                        outcome: Outcome::Accepted,
                    }
            }
            (ModelMessage::Screen(expected), FromHolder::Screen(screen)) => {
                screen.terminal == AGENT
                    && !screen.more_follows
                    && rows_in(screen) == in_a_map(&expected.rows)
            }
            (ModelMessage::Changed(_) | ModelMessage::Answered(_) | ModelMessage::Screen(_), _) => {
                false
            }
        }
    }

    fn send(&mut self, expected: &ModelMessage) -> Result<(), String> {
        let said = self
            .next_message_of_the_model()?
            .ok_or("the holder says nothing")?;
        if !self.is_what_the_model_sends(expected, &said) {
            return Err(format!("the holder says {said:?}"));
        }
        self.to_the_viewer.push_back(said);
        Ok(())
    }

    fn arrive(&mut self) {
        if let FromHolder::Screen(screen) = self.to_the_viewer.pop_front().unwrap() {
            self.rows.extend(rows_in(&screen));
            self.sequence = Some(screen.sequence);
            self.to_the_holder
                .push_back(FromTheViewer::Taken(screen.sequence));
        }
    }

    fn next_change(&mut self, request: Number, is_kept_on_disk: bool) -> TabChange {
        let mut tab = self.tab_after_each_change.last().unwrap().clone();
        let change = if is_kept_on_disk {
            tab.name = format!("name {}", request.0);
            TabChange::Name {
                tab: TAB,
                name: tab.name.clone(),
            }
        } else if tab.drawer_is_open {
            tab.drawer_is_open = false;
            TabChange::CloseDrawer { tab: TAB }
        } else {
            tab.drawer_is_open = true;
            TabChange::OpenDrawer {
                tab: TAB,
                room: ROOM,
            }
        };
        self.tab_after_each_change.push(tab);
        change
    }

    fn take_up(&mut self, is_kept_on_disk: bool) {
        let viewer = self.viewer.unwrap();
        match self.to_the_holder.pop_front().unwrap() {
            FromTheViewer::Taken(sequence) => {
                let taken = Taken {
                    terminal: AGENT,
                    sequence,
                };
                self.holder.take_counted(FromViewer::Taken(taken), viewer);
            }
            FromTheViewer::Asked(request) => {
                let change = self.next_change(request, is_kept_on_disk);
                self.change_the_tabs(viewer, (request_of(request), change));
            }
            FromTheViewer::Typed => {
                let input = Input {
                    terminal: AGENT,
                    source: InputSource::Typed,
                    known_refusals_with_input_full: 0,
                    bytes: b"k".to_vec(),
                };
                self.holder.take_counted(FromViewer::Input(input), viewer);
            }
        }
    }

    fn act(&mut self, act: &Act, states: (&ModelState, &ModelState)) -> Result<(), String> {
        let (before, after) = states;
        match act {
            Act::Attach => self.attach(),
            Act::BreakTheConnection => self.break_the_connection(),
            Act::ChangeARow(place) => self.change_a_row(*place, after.holder.number),
            Act::Send => return self.send(after.to_the_viewer.last().unwrap()),
            Act::Arrive => self.arrive(),
            Act::Ask(request) => self.to_the_holder.push_back(FromTheViewer::Asked(*request)),
            Act::TypeAKey => self.to_the_holder.push_back(FromTheViewer::Typed),
            Act::TakeUp => {
                let held_before = before.count_of_the_held_answers();
                self.take_up(after.count_of_the_held_answers() > held_before);
            }
            Act::SettleTheDisk => self.settle_the_disk(),
        }
        Ok(())
    }

    fn is_as_in(&mut self, state: &ModelState) -> Result<(), String> {
        let expected = in_a_map(&state.viewer.rows);
        if self.rows != expected {
            return Err(format!(
                "the viewer has the rows {:?} and not {expected:?}",
                self.rows
            ));
        }
        if self.viewer.is_none() || !state.owes_nothing() {
            return Ok(());
        }
        self.says_nothing()?;
        if self.refused_inputs == state.holder.typed.0 {
            Ok(())
        } else {
            Err(format!(
                "the holder took {} inputs and not {}",
                self.refused_inputs, state.holder.typed.0
            ))
        }
    }

    fn follow(&mut self, states: &[State]) -> Result<(), String> {
        let states: Vec<ModelState> = states.iter().map(ModelState::read).collect();
        for (step, pair) in states.windows(2).enumerate() {
            let [before, after] = pair else {
                continue;
            };
            let act = before.act_that_led_to(after);
            self.act(&act, (before, after))
                .and_then(|()| self.is_as_in(after))
                .map_err(|difference| format!("step {}, {act:?}: {difference}", step + 1))?;
        }
        Ok(())
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    let mut world = World::new();
    let outcome = world.follow(states);
    world.end();
    outcome
}

fn replay_to_a_rest(states: &[State]) -> Result<(), String> {
    let mut world = World::new();
    let outcome = world.follow(states).and_then(|()| world.says_nothing());
    world.end();
    outcome
}

#[test]
fn the_holder_does_what_the_model_does_for_a_viewer_that_leaves_and_comes_back() {
    VIEWER.is_what_the_code_does(
        ("viewerAsDesigned", "step"),
        &["attach", "breakTheConnection", "sendAScreen", "takeUp"],
    );
}

#[test]
fn the_holder_does_what_the_model_does_for_a_viewer_that_stays() {
    VIEWER.is_what_the_code_does(
        ("viewerAsDesigned", "stepOfAViewerThatStays"),
        &[
            "attach",
            "changeARow",
            "sendAScreen",
            "sendTheList",
            "sendAnAnswer",
            "settleTheDisk",
            "ask",
            "typeAKey",
            "arrive",
            "takeUp",
        ],
    );
}

#[test]
fn the_holder_does_not_what_the_model_does_without_a_safeguard() {
    VIEWER.is_not_what_the_code_does_in(&[
        "screensThatAreNotCounted",
        "returnThatForgetsTheNumberOfTheViewer",
        "answerThatOvertakesItsChange",
        "screenThatOvertakesAnAnswer",
    ]);
}

#[test]
fn the_holder_does_not_rest_while_a_screen_is_due() {
    VIEWER_THAT_COMES_TO_REST
        .is_not_what_the_code_does_in(&["screensThatNeedNewOutput", "screensThatWaitForTheDisk"]);
}
