#![cfg(test)]

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use hanji_configuration::definitions::Order;
use hanji_configuration::loading::ReadFiles;
use hanji_configuration::offers;
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::request::{Effect, Origin, QuestionNumber, TabRequest};
use hanji_configuration::runtime::{Runtime, Start};
use hanji_configuration::shipped::{ClaudeCommands, Shipped, SourceFile};
use hanji_configuration::tree::{NodeKind, Tree};
use hanji_configuration::view::{Condition, Connection, View, ViewedTab};
use hanji_lisp::{Content, Data};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use serde::Deserialize;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const MOST_SLICES: usize = 100_000;
const ONE_WAIT: Duration = Duration::from_secs(5);
const COMPUTERS: [Number; 2] = [Number(1), Number(2)];
const NUMBER_OF_THE_COPY: Number = Number(1);
const NUMBER_OF_THE_FIRST_FILES: Number = Number(2);
const NO_NAME: Number = Number(-1);

const DEFAULT: &str = r##"
(define-value 'number 0)
(define-part :tab-bar (lambda (view) (row (text "bar"))))
(define-part :agent-list (lambda (view) (column (text "list of 0"))))
(define-part :window
  (lambda (view)
    (column
      (tab-bar :height 30)
      (row :grow 1 (agent-list :width 200) (agent-terminal :grow 1)))))
(define-command 'review
  (lambda () (name-tab (open-tab :folder "~/of/0" :command '("sh")) "0")))
(set-options!
  :font-size 14
  :light-colors (table :background "#fefefe" :foreground "#010101")
  :dark-colors (table :background "#101010" :foreground "#eeeeee"))
"##;

const CONFIGURATIONS: Model = Model {
    file: "configurations.qnt",
    replay,
};

#[derive(Deserialize)]
struct Map<Key, Value> {
    #[serde(rename = "#map")]
    pairs: Vec<(Key, Value)>,
}

#[derive(Deserialize)]
struct ModelConfiguration {
    number: Number,
}

#[derive(Deserialize)]
struct ModelRunning {
    command: Number,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelOperation {
    question: Number,
    what: String,
    tab: Number,
    configuration: Number,
    sent_to: Number,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct App {
    in_force: ModelConfiguration,
    is_part_replaced: bool,
    is_default_chosen: bool,
    running: ModelRunning,
    asked: Vec<ModelOperation>,
    tabs: Map<Number, Map<Number, Number>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Act {
    #[serde(rename = "act")]
    name: String,
    kind: String,
    copy: String,
    question: Number,
    is_so: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct Shown {
    in_force: i64,
    list: String,
    is_the_default_chosen: bool,
    runs_a_command: bool,
    asked: Vec<String>,
    tabs: BTreeMap<(Number, u64), String>,
}

struct Asked {
    question: QuestionNumber,
    request: TabRequest,
    computer: Number,
}

struct Replayed {
    runtime: Runtime,
    now: Instant,
    files: Option<String>,
    copy: Option<String>,
    last_number: Number,
    appearance: Appearance,
    computer: Number,
    asked: Vec<Asked>,
    tabs: BTreeMap<(Number, u64), String>,
}

fn part_that(kind: &str, number: Number) -> String {
    let list = format!("(column (text \"list of {}\"))", number.0);
    let node = match kind {
        "failsToDraw" => "(car '())".to_owned(),
        "failsInTheDark" => {
            format!("(if (eq? (get view :appearance) ':dark) (car '()) {list})")
        }
        _ => list,
    };
    format!("(define-part :agent-list (lambda (view) {node}))")
}

fn written(kind: &str, number: Number) -> Option<String> {
    let first = match kind {
        "absent" => return None,
        "failsToLoad" => "(car '())",
        "opensATab" => "(open-tab :folder \"~/of/nobody\" :command '(\"sh\"))",
        "works" | "failsToDraw" | "failsInTheDark" => "",
        kind => panic!("the replay has no files of the kind {kind}"),
    };
    let part = part_that(kind, number);
    let number_of_it = number.0;
    Some(format!(
        "{first}
         (define-value 'number {number_of_it})
         (define (own-name) \"{number_of_it}\")
         (define-command 'review
           (lambda ()
             (name-tab (open-tab :folder \"~/of/{number_of_it}\" :command '(\"sh\")) (own-name))))
         {part}"
    ))
}

fn read(written: &str) -> ReadFiles {
    ReadFiles::read(&offers::language().unwrap(), |name| {
        if name == "init.scm" {
            Content::Bytes(written.as_bytes().to_vec())
        } else {
            Content::Missing
        }
    })
}

fn shipped() -> Shipped {
    Shipped {
        files: vec![SourceFile {
            name: "init.scm".to_owned(),
            text: DEFAULT.to_owned(),
        }],
        claude: ClaudeCommands::reporting_through("/hanji-holder report"),
    }
}

fn viewed(number: u64, name: &str) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            number: TabNumber(number),
            name: name.to_owned(),
            place: String::new(),
            folder: "/".to_owned(),
            agent: TerminalNumber(number),
            drawer: None,
            drawer_is_open: false,
            last_report_was_seen: false,
        },
        condition: Condition::Running,
        status: None,
        is_the_shell_running: false,
    }
}

fn operation(what: &str, of_the_tab: Option<u64>, (named, computer): (&str, Number)) -> String {
    let tab = of_the_tab.map_or_else(|| "a new tab".to_owned(), |tab| format!("the tab {tab}"));
    format!("{what} {tab} with {named} on the computer {}", computer.0)
}

impl Asked {
    fn shown(&self) -> String {
        match &self.request {
            TabRequest::Open { folder, .. } => operation("open", None, (folder, self.computer)),
            TabRequest::Name { tab, name } => operation("name", Some(tab.0), (name, self.computer)),
            TabRequest::Close { .. }
            | TabRequest::Move { .. }
            | TabRequest::OpenDrawer(_)
            | TabRequest::CloseDrawer(_) => format!("{:?}", self.request),
        }
    }
}

impl ModelOperation {
    fn shown(&self) -> String {
        let configuration = self.configuration.0;
        if self.what == "open" {
            return operation(
                "open",
                None,
                (&format!("~/of/{configuration}"), self.sent_to),
            );
        }
        let tab = u64::try_from(self.tab.0).unwrap();
        operation(
            "name",
            Some(tab),
            (&configuration.to_string(), self.sent_to),
        )
    }
}

impl Replayed {
    fn begun_with(act: &Act) -> Self {
        let mut replayed = Self {
            runtime: Runtime::of(
                (offers::language().unwrap(), shipped()),
                View::default(),
                Start::WithTheDefault,
            ),
            now: Instant::now(),
            files: written(&act.kind, NUMBER_OF_THE_FIRST_FILES),
            copy: written(&act.copy, NUMBER_OF_THE_COPY),
            last_number: NUMBER_OF_THE_FIRST_FILES,
            appearance: Appearance::Light,
            computer: COMPUTERS[0],
            asked: Vec::new(),
            tabs: BTreeMap::new(),
        };
        replayed.start();
        replayed
    }

    fn view(&self) -> View {
        let of_this_computer = self
            .tabs
            .iter()
            .filter(|((computer, _), _)| *computer == self.computer);
        View {
            tabs: of_this_computer
                .map(|((_, number), name)| viewed(*number, name))
                .collect(),
            size: Size {
                width: 1_200.0,
                height: 800.0,
            },
            is_active: true,
            appearance: self.appearance,
            connection: Connection::Attached,
            device: format!("computer {}", self.computer.0),
            font_size: 14.0,
            ..View::default()
        }
    }

    fn start(&mut self) {
        let start = Start::With {
            user: self.files.as_deref().map(read),
            copy: self.copy.as_deref().map(read),
        };
        let language = offers::language().unwrap();
        self.runtime = Runtime::of((language, shipped()), self.view(), start);
        self.asked.clear();
        self.settle();
    }

    fn settle(&mut self) {
        for _ in 0..MOST_SLICES {
            self.take_the_effects();
            if !self.runtime.has_work() && !self.runtime.wants_a_frame() {
                return;
            }
            self.runtime.a_frame_is_due();
            self.runtime.advance(self.now);
        }
        panic!("the runtime does not come to rest");
    }

    fn take_the_effects(&mut self) {
        for effect in self.runtime.effects() {
            match effect {
                Effect::Ask { question, request } => self.asked.push(Asked {
                    question,
                    request,
                    computer: self.computer,
                }),
                Effect::ReadTheConfigurationAgain => {
                    let files = self.files.as_deref().map(read);
                    self.runtime.take_the_files(files);
                }
                Effect::CameIntoForce { origin, files } => self.note_what_works(origin, &files),
                Effect::Do(_)
                | Effect::DoInAMoment(_)
                | Effect::AskTheFolder { .. }
                | Effect::OpenAMenu { .. }
                | Effect::OpenTheMenuOfTheFonts { .. }
                | Effect::OpenTheFolderPanel { .. }
                | Effect::Tell(_)
                | Effect::TheExpressionEnded(_)
                | Effect::LetTheOtherWindowReadIt
                | Effect::Log(_) => {}
            }
        }
    }

    fn note_what_works(&mut self, origin: Origin, files: &[(String, Vec<u8>)]) {
        match origin {
            Origin::Default => {}
            Origin::User | Origin::Copy => {
                let (_, bytes) = files.first().unwrap();
                self.copy = Some(String::from_utf8(bytes.clone()).unwrap());
            }
        }
    }

    fn number_in_force(&self) -> Number {
        match self.runtime.layers().values.read("number") {
            Some(Data::Integer(number)) => Number(i32::try_from(*number).unwrap()),
            held => panic!("the number in force is {held:?}"),
        }
    }

    fn save(&mut self, kind: &str) {
        self.last_number = Number(self.last_number.0 + 1);
        self.files = written(kind, self.last_number);
        let files = self.files.as_deref().map(read);
        self.runtime.take_the_files(files);
    }

    fn answer(&mut self, act: &Act, asked_in_the_model: &[ModelOperation]) -> Result<(), String> {
        let number = u64::try_from(act.question.0).unwrap();
        let index = self
            .asked
            .iter()
            .position(|asked| asked.question == QuestionNumber(number))
            .ok_or_else(|| format!("the question {number} was not asked"))?;
        let asked = self.asked.remove(index);
        let outcome = if act.is_so {
            let operation = asked_in_the_model
                .iter()
                .find(|operation| operation.question == act.question)
                .unwrap();
            self.what_the_holder_did(&asked, operation)
        } else {
            Outcome::Refused(Refusal::TooManyTabs)
        };
        self.runtime
            .take_the_answer((asked.question, outcome), self.now);
        Ok(())
    }

    fn what_the_holder_did(&mut self, asked: &Asked, operation: &ModelOperation) -> Outcome {
        let outcome = match &asked.request {
            TabRequest::Open { .. } => {
                let number = u64::try_from(operation.tab.0).unwrap();
                self.tabs.insert((asked.computer, number), String::new());
                Outcome::AcceptedWithTab(TabNumber(number))
            }
            TabRequest::Name { tab, name } => {
                if let Some(held) = self.tabs.get_mut(&(asked.computer, tab.0)) {
                    held.clone_from(name);
                }
                Outcome::Accepted
            }
            TabRequest::Close { .. }
            | TabRequest::Move { .. }
            | TabRequest::OpenDrawer(_)
            | TabRequest::CloseDrawer(_) => Outcome::Accepted,
        };
        self.runtime.set_the_view(self.view());
        outcome
    }

    fn take(&mut self, act: &Act, asked_in_the_model: &[ModelOperation]) -> Result<(), String> {
        match act.name.as_str() {
            "save" => self.save(&act.kind),
            "startAgain" => self.start(),
            "chooseTheDefault" => self.runtime.choose_the_default(act.is_so),
            "pressTheKey" => self.runtime.run(Order {
                command: "review".to_owned(),
                arguments: Vec::new(),
            }),
            "answer" => self.answer(act, asked_in_the_model)?,
            "waitFiveSeconds" => {
                self.now += ONE_WAIT;
                self.runtime.advance(self.now);
            }
            "changeTheView" => {
                self.appearance = if act.is_so {
                    Appearance::Dark
                } else {
                    Appearance::Light
                };
                self.runtime.set_the_view(self.view());
            }
            "changeTheComputer" => {
                let [first, second] = COMPUTERS;
                self.computer = if self.computer == first {
                    second
                } else {
                    first
                };
                self.runtime.window_changed_the_computer(self.view());
            }
            act => panic!("the replay has no act {act}"),
        }
        self.settle();
        Ok(())
    }

    fn list(&self) -> String {
        let trees = self.runtime.trees();
        let nodes = trees.agent_list.iter().flat_map(Tree::nodes);
        let texts = nodes.filter_map(|node| {
            if let NodeKind::Text(text) = &node.kind {
                Some(text.text.as_str())
            } else {
                None
            }
        });
        texts.collect()
    }

    fn shown(&self) -> Shown {
        Shown {
            in_force: i64::from(self.number_in_force().0),
            list: self.list(),
            is_the_default_chosen: self.runtime.is_the_default_chosen(),
            runs_a_command: self.runtime.next_change().is_some(),
            asked: self.asked.iter().map(Asked::shown).collect(),
            tabs: self.tabs.clone(),
        }
    }
}

fn shown_in_the_model(app: &App) -> Shown {
    let in_force = app.in_force.number.0;
    let tabs = app.tabs.pairs.iter().flat_map(|(computer, tabs)| {
        tabs.pairs.iter().map(|(tab, name)| {
            let name = if *name == NO_NAME {
                String::new()
            } else {
                name.0.to_string()
            };
            ((*computer, u64::try_from(tab.0).unwrap()), name)
        })
    });
    Shown {
        in_force: i64::from(in_force),
        list: format!(
            "list of {}",
            if app.is_part_replaced { 0 } else { in_force }
        ),
        is_the_default_chosen: app.is_default_chosen,
        runs_a_command: app.running.command != Number(0),
        asked: app.asked.iter().map(ModelOperation::shown).collect(),
        tabs: tabs.collect(),
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    let first: Act = states[0].read("last");
    let mut replayed = Replayed::begun_with(&first);
    let mut asked_before = Vec::new();
    for (index, state) in states.iter().enumerate() {
        let act: Act = state.read("last");
        let app: App = state.read("app");
        let step = format!("step {index} ({} {})", act.name, act.kind);
        if index > 0 {
            replayed
                .take(&act, &asked_before)
                .map_err(|difference| format!("{step}: {difference}"))?;
        }
        let expected = shown_in_the_model(&app);
        let shown = replayed.shown();
        if shown != expected {
            return Err(format!(
                "{step}: the model holds {expected:?}; the app holds {shown:?}"
            ));
        }
        asked_before = app.asked;
    }
    Ok(())
}

#[test]
fn an_app_does_what_the_model_does() {
    CONFIGURATIONS.is_what_the_code_does(
        ("configurationsToReplay", "step"),
        &[
            "begin",
            "save",
            "startAgain",
            "chooseTheDefault",
            "pressTheKey",
            "answer",
            "waitFiveSeconds",
            "changeTheView",
            "changeTheComputer",
        ],
    );
}

#[test]
fn an_app_does_not_do_what_a_model_without_a_safeguard_does() {
    CONFIGURATIONS.is_not_what_the_code_does_in(&[
        "filesThatAreNotDrawnOnTrial",
        "startThatDoesNotFallBack",
        "configurationThatDoesNotWait",
        "partThatIsTriedAgain",
        "loadingThatMayOperate",
        "answerThatAnyCommandTakes",
        "commandThatOutlivesTheComputer",
    ]);
}
