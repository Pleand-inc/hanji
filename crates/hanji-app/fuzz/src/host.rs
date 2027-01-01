use hanji_configuration::offers::{self, GREATEST_LENGTH, NODE, PERCENTAGE};
use hanji_lisp::{Call, Data, Function, Kind, Object, Objection, Reply};
use hanji_lisp_rules::Purpose;

use crate::choices::Choices;

const BYTES_OF_AN_OBJECT: usize = 64;
const MOST_FUNCTIONS: usize = 4;

#[derive(Debug)]
pub struct Host {
    pub functions: Vec<(Function, Purpose)>,
    pub values: Vec<(String, Data)>,
    pub objects: u32,
    choices: Choices,
    names_of_the_nodes: Vec<String>,
}

impl Host {
    pub fn answering_by(choices: Choices) -> Self {
        let nodes = offers::all()
            .into_iter()
            .filter(|offer| offer.gives == "a node");
        Self {
            functions: Vec::new(),
            values: Vec::new(),
            objects: 0,
            choices,
            names_of_the_nodes: nodes.map(|offer| offer.name).collect(),
        }
    }

    pub fn reply_to(&mut self, call: Call) -> Reply {
        let name = call.name;
        let mut arguments = call.arguments.into_iter().map(|argument| argument.data);
        match name.as_str() {
            "define-command" | "add-hook" => self.keep(arguments.nth(1), Purpose::Running),
            "define-part" => self.keep(arguments.nth(1), Purpose::Building),
            "define-value" | "set-value!" => {
                if let (Some(Data::Symbol(value)), Some(held)) =
                    (arguments.next(), arguments.next())
                {
                    self.values.retain(|(known, _)| *known != value);
                    self.values.push((value, held));
                }
                Reply::Value(Data::Boolean(true))
            }
            "value" => self.value_named(arguments.next()),
            "view" => Reply::Value(view()),
            "percent" => self.object(PERCENTAGE),
            "at-most" => self.object(GREATEST_LENGTH),
            _ if self.names_of_the_nodes.contains(&name) => self.object(NODE),
            _ => match self.choices.below(4) {
                1 => Reply::Refusal("no-such-tab".to_owned()),
                2 => Reply::Value(Data::Integer(7)),
                3 => Reply::Value(Data::List(vec![Data::Text("claude".to_owned())])),
                _ => Reply::Value(Data::Boolean(true)),
            },
        }
    }

    fn keep(&mut self, function: Option<Data>, purpose: Purpose) -> Reply {
        if let Some(Data::Function(function)) = function
            && self.functions.len() < MOST_FUNCTIONS
        {
            self.functions.push((function, purpose));
        }
        Reply::Value(Data::Boolean(true))
    }

    fn value_named(&self, name: Option<Data>) -> Reply {
        let held = self
            .values
            .iter()
            .find(|(known, _)| name == Some(Data::Symbol(known.clone())));
        held.map_or_else(undeclared, |(_, value)| Reply::Value(value.clone()))
    }

    fn object(&mut self, kind: u16) -> Reply {
        self.objects += 1;
        Reply::Object {
            object: Object {
                kind,
                number: self.objects,
            },
            bytes: BYTES_OF_AN_OBJECT,
        }
    }
}

fn undeclared() -> Reply {
    Reply::Fails(Objection {
        kind: Kind::Value,
        message: "the value is not declared".to_owned(),
        expected: "a declared name".to_owned(),
        found: "another".to_owned(),
        span: None,
    })
}

pub fn view() -> Data {
    let tab = Data::Table(vec![
        (":id".to_owned(), Data::Integer(1)),
        (":name".to_owned(), Data::Text("review".to_owned())),
    ]);
    Data::Table(vec![
        (":device".to_owned(), Data::Text("mac".to_owned())),
        (":tabs".to_owned(), Data::List(vec![tab])),
    ])
}
