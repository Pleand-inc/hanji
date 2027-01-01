#![cfg(test)]

use std::borrow::Borrow;
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::{Duration, Instant};

use hanji_configuration::candidate::{Candidate, CandidateStep, Settled};
use hanji_configuration::clicks::Clicks;
use hanji_configuration::definitions::Order;
use hanji_configuration::keys::{Combination, HeldKey, PressedKey};
use hanji_configuration::layout::{Layout, LinesOfOnePoint, NodePlace, Plan, Scrolls};
use hanji_configuration::lines::left_out::LeftOut;
use hanji_configuration::loading::ReadFiles;
use hanji_configuration::names::PartName;
use hanji_configuration::offers;
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::{
    Button, Key, KeyPhase, Letters, Modifiers, Mouse, MousePhase,
};
use hanji_configuration::request::{
    Act, Effect, NotKept, Notice, Origin, QuestionNumber, TabRequest,
};
use hanji_configuration::runtime::{Runtime, Start};
use hanji_configuration::shipped::{ClaudeCommands, Shipped, SourceFile};
use hanji_configuration::tree::{Node, NodeKind, PlaceName, Tree};
use hanji_configuration::values::Values;
use hanji_configuration::view::{Condition, Connection, View, ViewedTab};
use hanji_lisp::{Content, Data, Failure, Group, Kind, Language};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use hanji_system::places::configuration_of_hanji_in;

const MOST_SLICES: usize = 100_000;

pub const DEFAULT: &str = r##"
(define-value 'list-shown #t)
(define-command 'new-tab (lambda () (open-tab)))
(define-command 'close-shown (lambda () (close-tab (get (view) :selected))))
(define-command 'show (lambda (id) (select-tab id)))
(define (row-of tab)
  (row :height 20 :on-click (list 'show (get tab :id))
    (text :name-of (get tab :id) (get tab :name))))
(define-part :tab-bar
  (lambda (view) (row (text "default bar"))))
(define-part :agent-list
  (lambda (view) (column (text :height 20 "default list") (map row-of (get view :tabs)))))
(define-part :window
  (lambda (view)
    (column
      (tab-bar :height 30)
      (row :grow 1
        (when (value 'list-shown) (agent-list :width 200))
        (column :grow 1
          (agent-terminal :grow 1)
          (drawer :height (percent 40)))))))
(bind-key "cmd+t" 'new-tab)
(bind-key "cmd+w" 'close-shown)
(set-options!
  :new-tab-folder "~/"
  :new-tab-command (claude-command)
  :new-tab-resume-command (claude-resume-command)
  :font-size 14
  :light-colors (table :background "#fefefe" :foreground "#010101")
  :dark-colors (table :background "#101010" :foreground "#eeeeee"))
"##;

pub fn language() -> Language {
    offers::language().unwrap()
}

pub fn claude() -> ClaudeCommands {
    ClaudeCommands::reporting_through("/hanji-holder report")
}

pub fn shipped_with(default: &str) -> Shipped {
    Shipped {
        files: vec![SourceFile {
            name: "init.scm".to_owned(),
            text: default.to_owned(),
        }],
        claude: claude(),
    }
}

pub fn read(files: &[(&str, &str)]) -> ReadFiles {
    ReadFiles::read(&language(), |name| {
        files
            .iter()
            .find(|(held, _)| *held == name)
            .map_or(Content::Missing, |(_, text)| {
                Content::Bytes(text.as_bytes().to_vec())
            })
    })
}

pub fn read_of_the_user(files: &[(&str, &str)]) -> Option<ReadFiles> {
    let text_of = |name: &str| {
        let mut files = files.iter();
        files.find(|(held, _)| *held == name).map(|(_, text)| *text)
    };
    ReadFiles::of_the_user(
        &language(),
        |name| text_of(name).is_some(),
        |name| {
            text_of(name).map_or(Content::Missing, |text| {
                Content::Bytes(text.as_bytes().to_vec())
            })
        },
    )
}

pub fn places_and_kinds(
    left_out: impl IntoIterator<Item = impl Borrow<LeftOut>>,
) -> Vec<(String, Kind)> {
    let place_and_kind = |left_out: &LeftOut| {
        let failure = &left_out.failure;
        (failure.place.to_string(), failure.kind)
    };
    left_out
        .into_iter()
        .map(|left_out| place_and_kind(left_out.borrow()))
        .collect()
}

pub fn at(place: &str, kind: Kind) -> (String, Kind) {
    (place.to_owned(), kind)
}

pub fn tab(number: u64, name: &str) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            number: TabNumber(number),
            name: name.to_owned(),
            place: String::new(),
            folder: "~/work".to_owned(),
            agent: TerminalNumber(number * 10),
            drawer: None,
            drawer_is_open: false,
            last_report_was_seen: false,
        },
        condition: Condition::Running,
        status: None,
        is_the_shell_running: false,
    }
}

pub fn with_an_open_drawer(held: ViewedTab) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            drawer: Some(TerminalNumber(held.tab.number.0 * 10 + 1)),
            drawer_is_open: true,
            ..held.tab
        },
        is_the_shell_running: true,
        ..held
    }
}

pub fn view_of(tabs: Vec<ViewedTab>) -> View {
    View {
        selected: tabs.first().map(|held| held.tab.number),
        tabs,
        size: Size {
            width: 1_200.0,
            height: 800.0,
        },
        is_active: true,
        connection: Connection::Attached,
        device: "내 맥".to_owned(),
        font_size: 14.0,
        ..View::default()
    }
}

pub fn three_tabs() -> View {
    view_of(vec![tab(1, "하나"), tab(2, "둘"), tab(3, "셋")])
}

pub fn failures_with(
    (default, user): (&str, &str),
    view: &View,
) -> Result<Box<Settled>, Vec<Failure>> {
    let source = (Origin::User, Some(read(&[("init.scm", user)])));
    let mut candidate = Candidate::of(source, &language(), &shipped_with(default))?;
    let mut said = Vec::new();
    loop {
        match candidate.advance((10_000, view, &Values::default()), &mut said) {
            CandidateStep::GoesOn(further) => candidate = *further,
            CandidateStep::Settled(settled) => return Ok(Box::new(settled)),
            CandidateStep::Failed(failures) => return Err(failures),
        }
    }
}

pub fn failure_of(user: &str) -> Failure {
    let failures = failures_with((DEFAULT, user), &three_tabs()).unwrap_err();
    failures.into_iter().next().unwrap()
}

pub fn works(user: &str) -> Settled {
    *failures_with((DEFAULT, user), &three_tabs())
        .unwrap_or_else(|failures| panic!("{user} fails with {}", failures[0]))
}

pub fn part_with(node: &str) -> String {
    format!("(define-part :agent-list (lambda (view) {node}))")
}

pub const TREES_WITH_A_MISPLACED_DRAWER: [&str; 3] = [
    "(row (agent-terminal) (drawer))",
    "(column (drawer) (agent-terminal))",
    "(column (row (agent-terminal)) (drawer))",
];

pub fn window_with(node: &str) -> String {
    format!("(define-part :window (lambda (view) {node}))")
}

pub fn tree_of(node: &str) -> Tree {
    let settled = works(&part_with(node));
    settled.drawing.trees.agent_list.unwrap()
}

pub fn node_of(node: &str) -> Node {
    tree_of(node).nodes()[Tree::ROOT].clone()
}

pub fn fault_of(node: &str) -> Failure {
    failure_of(&part_with(node))
}

pub fn texts_of(tree: &Tree) -> Vec<String> {
    let nodes = tree.nodes().iter();
    nodes
        .filter_map(|node| {
            if let NodeKind::Text(text) = &node.kind {
                Some(text.text.clone())
            } else {
                None
            }
        })
        .collect()
}

pub const LINES: LinesOfOnePoint = LinesOfOnePoint {
    of_macos: 1.25,
    of_the_terminal: 1.5,
};

pub fn area_at(plan: &Plan, layout: &Layout, (part, way): (PartName, &[usize])) -> Area {
    let tree = plan.tree(part).unwrap();
    let number = way.iter().fold(Tree::ROOT, |number, child| {
        tree.nodes()[number].children[*child]
    });
    let mut placed = layout.placed.iter();
    placed
        .find(|placed| placed.node == NodePlace { part, number })
        .unwrap()
        .area
}

pub fn mouse_at(point: Point, (phase, milliseconds): (MousePhase, u64)) -> Mouse {
    Mouse {
        phase,
        button: Button::Left,
        clicks: 1,
        modifiers: Modifiers(0),
        point,
        milliseconds,
    }
}

pub fn order(command: &str) -> Order {
    Order {
        command: command.to_owned(),
        arguments: Vec::new(),
    }
}

pub fn key(written: &str) -> Key {
    let Combination { held, key } = Combination::written(written).unwrap();
    let bits = [
        (HeldKey::Command, 0x10_0000),
        (HeldKey::Control, 0x4_0000),
        (HeldKey::Option, 0x8_0000),
        (HeldKey::Shift, 0x2_0000),
    ];
    let bits = bits.into_iter().filter(|(one, _)| held.hold(*one));
    let (code, letters) = match key {
        PressedKey::Sign(sign) => (0, sign.to_string()),
        PressedKey::Named(code) => (code, String::new()),
    };
    Key {
        phase: KeyPhase::Press,
        code,
        modifiers: Modifiers(bits.map(|(_, bit)| bit).sum()),
        text: String::new(),
        letters: Letters {
            given: letters.clone(),
            without_modifiers: letters.clone(),
            with_shift: letters.clone(),
            with_command: letters,
        },
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Answer {
    Accepts,
    Refuses(Refusal),
    Waits,
}

pub struct World {
    pub runtime: Runtime,
    pub now: Instant,
    pub effects: Vec<Effect>,
    pub answers: VecDeque<Answer>,
    pub waiting: Option<(QuestionNumber, TabRequest)>,
    pub answer_of_the_folder: Result<(), NotKept>,
    next_tab: u64,
}

impl World {
    pub fn started((default, view): (&str, View), start: Start) -> Self {
        Self::shipping((shipped_with(default), view), start)
    }

    pub fn of_hanji(files: &[(&str, &str)]) -> Self {
        Self::of_hanji_seeing(files, three_tabs())
    }

    pub fn of_hanji_seeing(files: &[(&str, &str)], view: View) -> Self {
        let start = Start::With {
            user: read_of_the_user(files),
            copy: None,
        };
        Self::shipping((Shipped::with_the_default(claude()), view), start)
    }

    pub fn shipping((shipped, view): (Shipped, View), start: Start) -> Self {
        let mut world = Self {
            runtime: Runtime::of((language(), shipped), view, start),
            now: Instant::now(),
            effects: Vec::new(),
            answers: VecDeque::new(),
            waiting: None,
            answer_of_the_folder: Ok(()),
            next_tab: 100,
        };
        world.settle();
        world
    }

    pub fn with(user: &str) -> Self {
        Self::seeing(user, three_tabs())
    }

    pub fn seeing(user: &str, view: View) -> Self {
        let start = Start::With {
            user: Some(read(&[("init.scm", user)])),
            copy: None,
        };
        let world = Self::started((DEFAULT, view), start);
        assert_eq!(world.notices(), Vec::<String>::new());
        world
    }

    pub fn with_the_command(body: &str) -> Self {
        Self::with(&command_with(body))
    }

    pub fn after(body: &str) -> Self {
        let mut world = Self::with_the_command(body);
        world.run("go");
        world
    }

    pub fn left_out(&self) -> Vec<(String, Kind)> {
        places_and_kinds(self.runtime.layers().lines.left_out())
    }

    pub fn settle(&mut self) {
        for _ in 0..MOST_SLICES {
            if !self.runtime.has_work() && !self.runtime.wants_a_frame() {
                self.take_the_effects();
                return;
            }
            self.advance();
        }
        panic!("the runtime does not come to rest");
    }

    pub fn advance(&mut self) {
        self.runtime.a_frame_is_due();
        self.runtime.advance(self.now);
        self.take_the_effects();
    }

    fn take_the_effects(&mut self) {
        for effect in self.runtime.effects() {
            self.effects.push(effect.clone());
            if let Effect::AskTheFolder { question, .. } = effect {
                let answer = (question, self.answer_of_the_folder);
                self.runtime.take_the_answer_of_the_folder(answer, self.now);
                self.take_the_effects();
            } else if let Effect::Ask { question, request } = effect {
                match self.answers.pop_front().unwrap_or(Answer::Accepts) {
                    Answer::Accepts => self.accept((question, request)),
                    Answer::Refuses(refusal) => {
                        self.tell((question, Outcome::Refused(refusal)));
                    }
                    Answer::Waits => self.waiting = Some((question, request)),
                }
            }
        }
    }

    pub fn tell(&mut self, answer: (QuestionNumber, Outcome)) {
        self.runtime.take_the_answer(answer, self.now);
        self.take_the_effects();
    }

    pub fn accept_what_waits(&mut self) {
        let waiting = self.waiting.take().unwrap();
        self.accept(waiting);
        self.settle();
    }

    fn accept(&mut self, (question, request): (QuestionNumber, TabRequest)) {
        let mut view = self.runtime.view().clone();
        let mut outcome = Outcome::Accepted;
        match request {
            TabRequest::Open { folder, .. } => {
                let held = tab(self.next_tab, "");
                outcome = Outcome::AcceptedWithTab(held.tab.number);
                self.next_tab += 1;
                view.tabs.push(ViewedTab {
                    tab: Tab { folder, ..held.tab },
                    ..held
                });
            }
            TabRequest::Close { tab, .. } => {
                view.tabs.retain(|held| held.tab.number != tab);
                if view.selected == Some(tab) {
                    view.selected = view.tabs.first().map(|held| held.tab.number);
                }
            }
            TabRequest::Move { tab, place_from_1 } => {
                let from = view.tabs.iter().position(|held| held.tab.number == tab);
                let held = view.tabs.remove(from.unwrap());
                let to = usize::try_from(place_from_1).unwrap() - 1;
                view.tabs.insert(to, held);
            }
            TabRequest::Name { tab, name } => tab_in(&mut view, tab).name = name,
            TabRequest::OpenDrawer(tab) => tab_in(&mut view, tab).drawer_is_open = true,
            TabRequest::CloseDrawer(tab) => tab_in(&mut view, tab).drawer_is_open = false,
        }
        self.runtime.set_the_view(view);
        self.tell((question, outcome));
    }

    pub fn wait(&mut self, time: Duration) {
        self.now += time;
        self.advance();
        self.settle();
    }

    pub fn run(&mut self, command: &str) {
        self.runtime.run(order(command));
        self.settle();
    }

    pub fn press(&mut self, written: &str) -> bool {
        let order = self.runtime.order_of(&key(written));
        let is_bound = order.is_some();
        if let Some(order) = order {
            self.runtime.run(order);
        }
        self.settle();
        is_bound
    }

    pub fn plan(&self) -> Plan {
        let view = self.runtime.view();
        Plan {
            trees: self.runtime.trees().clone(),
            size: view.size,
            is_the_drawer_open: view.is_the_drawer_open(),
            lines: LINES,
        }
    }

    pub fn click(&mut self, part: PartName, way: &[usize]) {
        let plan = self.plan();
        let layout = plan.layout(&Scrolls::default());
        let area = area_at(&plan, &layout, (part, way));
        let point = Point {
            x: area.x + area.width / 2.0,
            y: area.y + area.height / 2.0,
        };
        let mut clicks = Clicks::default();
        for phase in [MousePhase::Press, MousePhase::Release] {
            let mouse = mouse_at(point, (phase, 0));
            if let Some(order) = clicks.take((mouse, 500), (&plan, &layout)) {
                self.runtime.run(order);
            }
        }
        self.settle();
    }

    pub fn save(&mut self, user: &str) {
        self.runtime
            .take_the_files(Some(read(&[("init.scm", user)])));
        self.settle();
    }

    pub fn save_the_files(&mut self, files: &[(&str, &str)]) {
        self.runtime.take_the_files(read_of_the_user(files));
        self.settle();
    }

    pub fn change_the_view(&mut self, change: impl FnOnce(&mut View)) {
        let mut view = self.runtime.view().clone();
        change(&mut view);
        self.runtime.set_the_view(view);
        self.settle();
    }

    pub fn value(&self, name: &str) -> Data {
        self.runtime.layers().values.read(name).unwrap().clone()
    }

    pub fn seen(&self) -> Data {
        self.value("seen")
    }

    pub fn requests(&self) -> Vec<TabRequest> {
        self.effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Ask { request, .. } = effect {
                    Some(request.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn acts(&self) -> Vec<Act> {
        self.effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Do(act) | Effect::DoInAMoment(act) = effect {
                    Some(act.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn told(&self) -> Vec<Notice> {
        self.effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Tell(notice) = effect {
                    Some(notice.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn notices(&self) -> Vec<String> {
        self.told()
            .into_iter()
            .filter_map(|notice| match notice {
                Notice::Happened(text) | Notice::NoTabWasOpened(text) | Notice::Lasts(_, text) => {
                    Some(text)
                }
                Notice::Ended(_) => None,
            })
            .collect()
    }

    pub fn log(&self) -> Vec<String> {
        self.effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Log(text) = effect {
                    Some(text.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn failure(&self) -> String {
        let log = self.log();
        let is_a_failure = |line: &&String| !line.contains("in force");
        log.iter().rfind(is_a_failure).cloned().unwrap_or_default()
    }

    pub fn texts(&self, part: PartName) -> Vec<String> {
        self.runtime.trees().of(part).map_or_default(texts_of)
    }

    pub fn list(&self) -> Vec<String> {
        self.texts(PartName::AgentList)
    }

    pub fn count_in_the_log(&self, text: &str) -> usize {
        self.log().iter().filter(|line| line.contains(text)).count()
    }

    pub fn forget(&mut self) {
        self.effects.clear();
    }
}

fn tab_in(view: &mut View, number: TabNumber) -> &mut Tab {
    let mut tabs = view.tabs.iter_mut();
    let held = tabs.find(|held| held.tab.number == number);
    &mut held.unwrap().tab
}

pub fn evaluations_with_a_yes(group: Group) -> [bool; 3] {
    match group {
        Group::Everywhere => [true, true, true],
        Group::Loading => [true, false, false],
        Group::Building => [false, true, false],
        Group::Running => [false, false, true],
        Group::LoadingAndRunning => [true, false, true],
        Group::BuildingAndRunning => [false, true, true],
    }
}

pub fn part_that_calls(call: &str) -> String {
    let made = format!("(let ((made {call})) (column");
    if call.starts_with(&format!("({}", PlaceName::TerminalSample.word())) {
        return format!("(define-part :settings (lambda (state options) {made}))))");
    }
    format!("(define-part :window (lambda (state) {made} (agent-terminal)))))")
}

pub fn command_with(body: &str) -> String {
    format!("(define-value 'seen #f)\n(define-command 'go (lambda () {body}))")
}

pub fn text(text: &str) -> Data {
    Data::Text(text.to_owned())
}

pub fn word(word: &str) -> Data {
    Data::Symbol(word.to_owned())
}

pub fn is_true(data: &Data) -> bool {
    *data == Data::Boolean(true)
}

pub struct Home {
    pub path: PathBuf,
}

impl Home {
    pub fn named(name: &str) -> Self {
        let folder = env::temp_dir();
        let folder = if cfg!(windows) {
            folder
        } else {
            folder.canonicalize().unwrap()
        };
        let path = folder.join(format!("hanji-app-{}-{name}", process::id()));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    pub fn configuration(&self) -> PathBuf {
        configuration_of_hanji_in(&self.path)
    }

    pub fn write(&self, file: &str, text: &str) {
        let path = self.configuration().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn text_of(&self, file: &str) -> String {
        fs::read_to_string(self.configuration().join(file)).unwrap()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.path).unwrap_or_else(drop);
    }
}
