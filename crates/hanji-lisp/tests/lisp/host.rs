#![cfg(test)]

use std::collections::VecDeque;

use hanji_lisp::{
    Call, Configuration, Content, Data, Evaluation, Failure, FaultsStand, Function, Group, Kind,
    Language, Limits, Loading, Object, Objection, Offer, Parameter, Place, Purpose, Reading, Reply,
    Shape, Span, Spent, Takes, Turn,
};

pub const KIBIBYTE: usize = 1_024;
pub const MEBIBYTE: usize = 1_024 * KIBIBYTE;
pub const NODE: u16 = 0;
const STEPS_AT_ONCE: usize = 1_000;
pub const BYTES_OF_A_NODE: usize = 64;

fn offer(name: &str, allowed: Group, shape: Shape) -> Offer {
    Offer {
        name: name.to_owned(),
        allowed,
        shape,
        gives: "#t".to_owned(),
        sentence: format!("Does what {name} says."),
        example: String::new(),
    }
}

fn with_example(offer: Offer, example: &str) -> Offer {
    Offer {
        example: example.to_owned(),
        ..offer
    }
}

fn needing(needed: Vec<Parameter>) -> Shape {
    Shape {
        needed,
        ..Shape::default()
    }
}

fn needing_at_the_argument(needed: Vec<Parameter>) -> Shape {
    Shape {
        needed,
        faults_stand: FaultsStand::AtTheArgument,
        ..Shape::default()
    }
}

fn words(words: &[&str]) -> Takes {
    Takes::OneOf(words.iter().map(|word| (*word).to_owned()).collect())
}

fn id() -> Parameter {
    Parameter::new(
        "id",
        Takes::Integer {
            least: 1,
            most: i64::MAX,
        },
    )
}

fn data(name: &str) -> Parameter {
    Parameter::new(
        name,
        Takes::Data {
            most_bytes: 64 * KIBIBYTE,
        },
    )
}

fn text(name: &str, most_bytes: usize) -> Parameter {
    Parameter::new(name, Takes::Text { most_bytes })
}

fn offers_while_loading() -> Vec<Offer> {
    let name = || Parameter::new("name", Takes::Symbol);
    let function = || Parameter::new("function", Takes::Function);
    vec![
        with_example(
            offer(
                "define-command",
                Group::Loading,
                needing_at_the_argument(vec![name(), function()]),
            ),
            "(define-command 'review (lambda () (open-tab)))",
        ),
        with_example(
            offer(
                "define-part",
                Group::Loading,
                needing(vec![
                    Parameter::new("name", words(&[":window", ":tab-bar", ":agent-list"])),
                    function(),
                ]),
            ),
            "(define-part :tab-bar (lambda (view) (text \"tabs\")))",
        ),
        with_example(
            offer(
                "define-value",
                Group::Loading,
                needing_at_the_argument(vec![name(), data("first")]),
            ),
            "(define-value 'narrow #f)",
        ),
        with_example(
            offer("claude-command", Group::LoadingAndRunning, Shape::default()),
            "(claude-command)",
        ),
        with_example(
            offer(
                "log-message",
                Group::Everywhere,
                needing(vec![text("text", 64 * KIBIBYTE)]),
            ),
            "(log-message \"ready\")",
        ),
    ]
}

fn offers_while_building() -> Vec<Offer> {
    vec![
        with_example(
            offer(
                "row",
                Group::Building,
                Shape {
                    properties: vec![Parameter::new(
                        ":gap",
                        Takes::Number {
                            least: 0.0,
                            most: 100.0,
                        },
                    )],
                    rest: Some(Parameter::new("child", Takes::Object(NODE)).or_false()),
                    ..Shape::default()
                },
            ),
            "(row :gap 4 (text \"a\") #f)",
        ),
        with_example(
            offer(
                "text",
                Group::Building,
                Shape {
                    properties: vec![Parameter::new(":bold", Takes::Boolean)],
                    needed: vec![text("text", KIBIBYTE)],
                    ..Shape::default()
                },
            ),
            "(text :bold #t \"a\")",
        ),
        with_example(
            offer(
                "value",
                Group::BuildingAndRunning,
                needing(vec![Parameter::new("name", Takes::Symbol)]),
            ),
            "(value 'wide)",
        ),
    ]
}

fn offers_while_running() -> Vec<Offer> {
    let command = |name: &str| Parameter::new(name, Takes::Texts).or_false();
    let place = || {
        Parameter::new(
            "place",
            Takes::Integer {
                least: 1,
                most: 100,
            },
        )
    };
    let size = Parameter::new(
        "size",
        Takes::Number {
            least: 8.0,
            most: 32.0,
        },
    );
    let on_tabs = |name: &str, needed: Vec<Parameter>| offer(name, Group::Running, needing(needed));
    vec![
        with_example(
            offer(
                "open-tab",
                Group::Running,
                Shape {
                    properties: vec![
                        text(":folder", 4 * KIBIBYTE).or_false(),
                        command(":command"),
                        command(":resume-command"),
                    ],
                    ..Shape::default()
                },
            ),
            "(open-tab :folder \"~/work\")",
        ),
        with_example(on_tabs("close-tab", vec![id()]), "(close-tab 1)"),
        with_example(on_tabs("select-tab", vec![id()]), "(select-tab 1)"),
        with_example(on_tabs("move-tab", vec![id(), place()]), "(move-tab 1 2)"),
        with_example(
            on_tabs("name-tab", vec![id(), text("name", KIBIBYTE)]),
            "(name-tab 1 \"review\")",
        ),
        with_example(on_tabs("set-font-size!", vec![size]), "(set-font-size! 14)"),
        with_example(
            on_tabs(
                "set-value!",
                vec![Parameter::new("name", Takes::Symbol), data("value")],
            ),
            "(set-value! 'wide #t)",
        ),
        with_example(on_tabs("view", Vec::new()), "(view)"),
        with_example(
            offer(
                "scroll",
                Group::Running,
                Shape {
                    needed: vec![Parameter::new("lines", Takes::Anything)],
                    optional: vec![Parameter::new("options", Takes::Table)],
                    ..Shape::default()
                },
            ),
            "(scroll 1 (table :smooth #t))",
        ),
    ]
}

pub fn all_offers() -> Vec<Offer> {
    let mut offers = offers_while_loading();
    offers.extend(offers_while_building());
    offers.extend(offers_while_running());
    offers
}

pub fn language() -> Language {
    Language::with(all_offers(), vec!["a node".to_owned()]).unwrap()
}

#[derive(Default)]
pub struct Host {
    pub asked: Vec<String>,
    pub logged: Vec<String>,
    pub replies: VecDeque<Reply>,
    pub values: Vec<(String, Data)>,
    pub commands: Vec<(String, Function, Span)>,
    pub parts: Vec<(String, Function)>,
    pub tabs: i64,
    pub nodes: u32,
}

fn word_in(call: &Call) -> String {
    let name = &call.arguments[0].data;
    let Data::Symbol(word) = name else {
        panic!("{} got {name:?} as a name", call.name);
    };
    word.clone()
}

fn function_in(call: &Call) -> Function {
    let given = &call.arguments[1].data;
    let Data::Function(function) = given else {
        panic!("{} got {given:?} as a function", call.name);
    };
    *function
}

fn shown_call(call: &Call) -> String {
    let properties = call
        .properties
        .iter()
        .map(|(name, argument)| format!(" {name} {}", shown(&argument.data)));
    let arguments = call
        .arguments
        .iter()
        .map(|argument| format!(" {}", shown(&argument.data)));
    let parts: String = properties.chain(arguments).collect();
    format!("({}{parts})", call.name)
}

impl Host {
    pub fn reply_to(&mut self, call: &Call, place_of: impl Fn(Span) -> Place) -> Reply {
        self.asked.push(shown_call(call));
        if let Some(reply) = self.replies.pop_front() {
            return reply;
        }
        match call.name.as_str() {
            "define-command" => return self.define_a_command(call, place_of),
            "define-part" => self.parts.push((word_in(call), function_in(call))),
            "define-value" => self
                .values
                .push((word_in(call), call.arguments[1].data.clone())),
            "log-message" => self.logged.push(shown(&call.arguments[0].data)),
            "open-tab" => {
                self.tabs += 1;
                return Reply::Value(Data::Integer(self.tabs));
            }
            "row" | "text" => {
                self.nodes += 1;
                return Reply::Object {
                    object: Object {
                        kind: NODE,
                        number: self.nodes,
                    },
                    bytes: BYTES_OF_A_NODE,
                };
            }
            "value" => return self.value(call),
            "set-value!" => return self.set_a_value(call),
            "view" => {
                return Reply::Value(Data::Table(vec![(
                    ":tabs".to_owned(),
                    Data::List(vec![Data::Table(vec![(
                        ":name".to_owned(),
                        Data::Text("review".to_owned()),
                    )])]),
                )]));
            }
            _ => {}
        }
        Reply::Value(Data::Boolean(true))
    }

    fn define_a_command(&mut self, call: &Call, place_of: impl Fn(Span) -> Place) -> Reply {
        let name = word_in(call);
        if let Some((_, _, first)) = self.commands.iter().find(|(held, ..)| *held == name) {
            return Reply::Fails(Objection {
                kind: Kind::Duplicate,
                message: format!(
                    "the command {name} is set twice, first at {}",
                    place_of(*first)
                ),
                expected: "one place".to_owned(),
                found: "two".to_owned(),
                span: Some(call.arguments[0].span),
            });
        }
        self.commands
            .push((name, function_in(call), call.arguments[0].span));
        Reply::Value(Data::Boolean(true))
    }

    fn value(&self, call: &Call) -> Reply {
        let name = word_in(call);
        self.values
            .iter()
            .find(|(held, _)| *held == name)
            .map_or_else(
                || undeclared(&name),
                |(_, value)| Reply::Value(value.clone()),
            )
    }

    fn set_a_value(&mut self, call: &Call) -> Reply {
        let name = word_in(call);
        let Some((_, value)) = self.values.iter_mut().find(|(held, _)| *held == name) else {
            return undeclared(&name);
        };
        *value = call.arguments[1].data.clone();
        Reply::Value(Data::Boolean(true))
    }
}

fn undeclared(name: &str) -> Reply {
    Reply::Fails(Objection {
        kind: Kind::Value,
        message: format!("the value {name} is not declared"),
        expected: "a declared name".to_owned(),
        found: name.to_owned(),
        span: None,
    })
}

pub fn shown(data: &Data) -> String {
    match data {
        Data::Boolean(true) => "#t".to_owned(),
        Data::Boolean(false) => "#f".to_owned(),
        Data::Integer(integer) => integer.to_string(),
        Data::Decimal(decimal) => format!("{decimal:?}"),
        Data::Symbol(word) => word.clone(),
        Data::Text(text) => format!("\"{text}\""),
        Data::List(items) => {
            let items: Vec<_> = items.iter().map(shown).collect();
            format!("({})", items.join(" "))
        }
        Data::Table(entries) => {
            let entries: Vec<_> = entries
                .iter()
                .map(|(name, value)| format!(" {name} {}", shown(value)))
                .collect();
            format!("(table{})", entries.concat())
        }
        Data::Object(object) => format!("<object {}>", object.number),
        Data::Function(_) => "<function>".to_owned(),
        Data::Refusal(reason) => format!("<refusal {reason}>"),
        Data::Other(text) => format!("<{text}>"),
    }
}

pub struct Ended {
    pub result: Result<Data, Failure>,
    pub spent: Spent,
}

impl Ended {
    pub fn shown(self) -> String {
        shown(&self.result.unwrap())
    }

    pub fn failure(self) -> Failure {
        self.result.unwrap_err()
    }
}

pub struct Loaded {
    pub ended: Ended,
    pub host: Host,
    pub configuration: Option<Configuration>,
}

pub fn read(files: &[(&str, &str)]) -> Result<Loading, Vec<Failure>> {
    let mut reading = Reading::starting_at(&language(), "init.scm");
    while let Some(wanted) = reading.wanted().map(str::to_owned) {
        let held = files.iter().find(|(name, _)| *name == wanted);
        reading.give(held.map_or(Content::Missing, |(_, text)| {
            Content::Bytes(text.as_bytes().to_vec())
        }));
    }
    reading.end()
}

pub fn load(mut loading: Loading, mut host: Host) -> Loaded {
    loop {
        match loading.advance(STEPS_AT_ONCE) {
            Turn::Paused => {}
            Turn::Asked(call) => {
                let reply = host.reply_to(&call, |span| loading.place_of(span));
                loading.reply(reply);
            }
            Turn::Ended(result) => {
                return Loaded {
                    ended: Ended {
                        result,
                        spent: loading.spent(),
                    },
                    host,
                    configuration: loading.end(),
                };
            }
        }
    }
}

pub fn failures_of(files: &[(&str, &str)]) -> Vec<Failure> {
    match read(files) {
        Ok(loading) => load(loading, Host::default())
            .ended
            .result
            .err()
            .into_iter()
            .collect(),
        Err(failures) => failures,
    }
}

pub fn failure_of(text: &str) -> Failure {
    let mut failures = failures_of(&[("init.scm", text)]);
    assert_eq!(failures.len(), 1, "{text} fails once: {failures:?}");
    failures.remove(0)
}

pub struct App {
    pub host: Host,
    pub configuration: Configuration,
}

impl App {
    pub fn of(text: &str) -> Self {
        Self::of_files(&[("init.scm", text)])
    }

    pub fn of_files(files: &[(&str, &str)]) -> Self {
        let loaded = load(read(files).unwrap(), Host::default());
        loaded.ended.result.unwrap();
        Self {
            host: loaded.host,
            configuration: loaded.configuration.unwrap(),
        }
    }

    pub fn command(&self, name: &str) -> Function {
        self.host
            .commands
            .iter()
            .find(|(held, ..)| held == name)
            .unwrap()
            .1
    }

    pub fn part(&self, name: &str) -> Function {
        self.host
            .parts
            .iter()
            .find(|(held, _)| held == name)
            .unwrap()
            .1
    }

    pub fn end(&mut self, mut evaluation: Evaluation) -> Ended {
        loop {
            match evaluation.advance(&mut self.configuration, STEPS_AT_ONCE) {
                Turn::Paused => {}
                Turn::Asked(call) => {
                    let place_of = |span| self.configuration.place_of(span);
                    evaluation.reply(self.host.reply_to(&call, place_of));
                }
                Turn::Ended(result) => {
                    return Ended {
                        result,
                        spent: evaluation.spent(),
                    };
                }
            }
        }
    }

    pub fn run_with(&mut self, name: &str, arguments: Vec<Data>) -> Ended {
        let function = self.command(name);
        self.end(Evaluation::of(function, Purpose::Running, arguments))
    }

    pub fn run(&mut self, name: &str) -> Ended {
        self.run_with(name, Vec::new())
    }

    pub fn build(&mut self, name: &str) -> Ended {
        let function = self.part(name);
        let view = Data::Table(Vec::new());
        self.end(Evaluation::of(function, Purpose::Building, vec![view]))
    }

    pub fn run_within(&mut self, name: &str, limits: Limits) -> Ended {
        let function = self.command(name);
        let evaluation = Evaluation::of(function, Purpose::Running, Vec::new());
        self.end(evaluation.within(limits))
    }
}

pub fn with_command(definitions: &str, body: &str) -> App {
    App::of(&format!(
        "{definitions}\n(define-command 'run (lambda () {body}))"
    ))
}

pub fn ending_of(body: &str) -> Ended {
    with_command("", body).run("run")
}

pub fn value_of(body: &str) -> String {
    ending_of(body).shown()
}

pub fn kind_of(body: &str) -> Kind {
    ending_of(body).failure().kind
}

pub fn check_values(rows: &[(&str, &str)]) {
    for (body, expected) in rows {
        let ended = ending_of(body);
        let found = match &ended.result {
            Ok(data) => shown(data),
            Err(failure) => failure.to_string(),
        };
        assert_eq!(&found, expected, "the value of {body}");
    }
}
