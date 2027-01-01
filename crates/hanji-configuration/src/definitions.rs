use hanji_lisp::{Call, Data, Function, Kind, Place, Span};

use crate::complaint::Complaint;
use crate::declared_example::DeclaredExample;
use crate::defined_command::DefinedCommand;
use crate::keys::{Combination, Reach, WrittenKey};
use crate::moments::AddedFunction;
use crate::names::PartName;
use crate::options::Options;
use crate::pipe::order::KeyFromEveryApp;

const MOST_VALUES: usize = 256;
const COMMAND_FOR_EVERY_APP: &str = "toggle-quick-terminal";

#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    pub command: String,
    pub arguments: Vec<Data>,
}

impl Order {
    #[must_use]
    pub fn runs_without_a_value(&self, command: &str) -> bool {
        self.command == command && self.arguments.is_empty()
    }

    #[must_use]
    pub fn with(self, last: Data) -> Self {
        let arguments = self.arguments.into_iter().chain([last]).collect();
        Self { arguments, ..self }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Defined {
    pub function: Function,
    pub span: Span,
}

#[derive(Clone, PartialEq, Debug)]
pub struct DeclaredValue {
    pub name: String,
    pub first: Data,
    span: Span,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Does {
    Runs { order: Order, named_at: Span },
    Nothing,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Binding {
    pub key: Combination,
    pub reach: Reach,
    pub does: Does,
    pub span: Span,
}

impl Binding {
    #[must_use]
    pub fn from_every_app(&self) -> Option<KeyFromEveryApp> {
        match (&self.reach, &self.does) {
            (Reach::EveryApp { written }, Does::Runs { .. }) => Some(KeyFromEveryApp {
                written: written.clone(),
                modifiers: self.key.held.modifiers(),
                key: self.key.key.into(),
            }),
            (Reach::EveryApp { .. }, Does::Nothing) | (Reach::ItsWindows, _) => None,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Definitions {
    pub commands: Vec<DefinedCommand>,
    pub parts: Vec<(PartName, Defined)>,
    pub values: Vec<DeclaredValue>,
    pub bindings: Vec<Binding>,
    pub examples: Vec<DeclaredExample>,
    pub added_functions: Vec<AddedFunction>,
    pub options: Options,
    options_at: Vec<(String, Span)>,
}

pub(super) fn duplicate(what: &str, [first, second]: [Place; 2]) -> Complaint {
    Complaint::new(
        Kind::Duplicate,
        format!("{what} is set twice, at {first} and at {second}"),
    )
    .expecting("one place that sets it")
    .finding("two places")
    .first_set_at(first)
}

pub(super) fn check_what_a_key_reaches(reach: &Reach, command: &str) -> Result<(), Complaint> {
    match reach {
        Reach::EveryApp { written } if command != COMMAND_FOR_EVERY_APP => Err(Complaint::new(
            Kind::Value,
            format!("`{written}` runs `{COMMAND_FOR_EVERY_APP}` alone"),
        )
        .expecting(format!("`{COMMAND_FOR_EVERY_APP}`"))
        .finding(format!("`{command}`"))),
        Reach::EveryApp { .. } | Reach::ItsWindows => Ok(()),
    }
}

pub(super) fn lost(call: &Call) -> Complaint {
    Complaint::new(
        Kind::Internal,
        format!(
            "`{}` lost an argument, which is a fault of hanji",
            call.name
        ),
    )
}

pub(super) fn word_in(call: &Call) -> Result<(&str, Span), Complaint> {
    match call.arguments.first() {
        Some(argument) => match &argument.data {
            Data::Symbol(word) | Data::Text(word) => Ok((word, argument.span)),
            Data::Boolean(_)
            | Data::Integer(_)
            | Data::Decimal(_)
            | Data::List(_)
            | Data::Table(_)
            | Data::Object(_)
            | Data::Function(_)
            | Data::Refusal(_)
            | Data::Other(_) => Err(lost(call)),
        },
        None => Err(lost(call)),
    }
}

pub(super) fn function_in(call: &Call) -> Result<Defined, Complaint> {
    if let Some(argument) = call.arguments.get(1)
        && let Data::Function(function) = argument.data
    {
        Ok(Defined {
            function,
            span: call.span,
        })
    } else {
        Err(lost(call))
    }
}

impl Definitions {
    #[must_use]
    pub fn defined_command(&self, name: &str) -> Option<&DefinedCommand> {
        self.commands.iter().find(|held| held.name == name)
    }

    #[must_use]
    pub fn command(&self, name: &str) -> Option<Defined> {
        self.defined_command(name).map(|held| held.defined)
    }

    #[must_use]
    pub fn part(&self, name: PartName) -> Option<Defined> {
        self.parts
            .iter()
            .find(|(held, _)| *held == name)
            .map(|(_, defined)| *defined)
    }

    #[must_use]
    pub fn place_of_the_option(&self, name: &str) -> Option<Span> {
        self.options_at
            .iter()
            .find(|(held, _)| held == name)
            .map(|(_, span)| *span)
    }

    #[must_use]
    pub fn binding(&self, key: Combination) -> Option<&Binding> {
        self.bindings.iter().find(|binding| binding.key == key)
    }

    pub fn take(&mut self, call: &Call, place_of: impl Fn(Span) -> Place) -> Result<(), Complaint> {
        let both = |first: Span| [place_of(first), place_of(call.span)];
        match call.name.as_str() {
            "define-command" => {
                let (name, at) = word_in(call)?;
                if let Some(first) = self.command(name) {
                    let what = format!("the command `{name}`");
                    return Err(duplicate(&what, both(first.span)).at(at));
                }
                self.commands.push(DefinedCommand::of(call)?);
            }
            "define-part" => {
                let (word, at) = word_in(call)?;
                let name = PartName::of(word).ok_or_else(|| lost(call))?;
                if let Some(first) = self.part(name) {
                    let what = format!("the part `{word}`");
                    return Err(duplicate(&what, both(first.span)).at(at));
                }
                self.parts.push((name, function_in(call)?));
            }
            "define-value" => self.declare(call, both)?,
            "define-example" => self.keep_an_example(DeclaredExample::of_a_node(call)?, both)?,
            "define-window-example" => {
                self.keep_an_example(DeclaredExample::of_the_window(call)?, both)?;
            }
            "bind-key" | "unbind-key" => self.bind(call, both)?,
            "add-hook" => {
                let added = AddedFunction::after(self.added_functions.len(), call)?;
                self.added_functions.push(added);
            }
            "set-options!" => self.set_options(call, both)?,
            _ => return Err(lost(call)),
        }
        Ok(())
    }

    fn keep_an_example(
        &mut self,
        example: DeclaredExample,
        both: impl Fn(Span) -> [Place; 2],
    ) -> Result<(), Complaint> {
        let mut held = self.examples.iter();
        if let Some(first) = held.find(|held| held.name == example.name) {
            let what = format!("the example `{}`", example.name);
            return Err(duplicate(&what, both(first.span)).at(example.named_at));
        }
        self.examples.push(example);
        Ok(())
    }

    fn declare(&mut self, call: &Call, both: impl Fn(Span) -> [Place; 2]) -> Result<(), Complaint> {
        let (name, at) = word_in(call)?;
        if let Some(first) = self.values.iter().find(|value| value.name == name) {
            return Err(duplicate(&format!("the value `{name}`"), both(first.span)).at(at));
        }
        if self.values.len() == MOST_VALUES {
            return Err(Complaint::new(
                Kind::Value,
                format!("a configuration declares at most {MOST_VALUES} values"),
            )
            .expecting(format!("at most {MOST_VALUES} values"))
            .finding("one more"));
        }
        let first = call.arguments.get(1).ok_or_else(|| lost(call))?;
        self.values.push(DeclaredValue {
            name: name.to_owned(),
            first: first.data.clone(),
            span: call.span,
        });
        Ok(())
    }

    fn bind(&mut self, call: &Call, both: impl Fn(Span) -> [Place; 2]) -> Result<(), Complaint> {
        let (text, at) = word_in(call)?;
        let WrittenKey {
            combination: key,
            reach,
        } = WrittenKey::read(text).map_err(|complaint| complaint.at(at))?;
        if let Some(first) = self.binding(key) {
            return Err(duplicate(&format!("the key `{key}`"), both(first.span)).at(at));
        }
        let mut arguments = call.arguments.iter().skip(1);
        let does = match arguments.next() {
            Some(named) => {
                let Data::Symbol(command) = &named.data else {
                    return Err(lost(call));
                };
                check_what_a_key_reaches(&reach, command)
                    .map_err(|complaint| complaint.at(named.span))?;
                Does::Runs {
                    order: Order {
                        command: command.clone(),
                        arguments: arguments.map(|argument| argument.data.clone()).collect(),
                    },
                    named_at: named.span,
                }
            }
            None => Does::Nothing,
        };
        self.bindings.push(Binding {
            key,
            reach,
            does,
            span: call.span,
        });
        Ok(())
    }

    fn set_options(
        &mut self,
        call: &Call,
        both: impl Fn(Span) -> [Place; 2],
    ) -> Result<(), Complaint> {
        for (name, argument) in &call.properties {
            if let Some(first) = self.place_of_the_option(name) {
                let what = format!("the option `{name}`");
                return Err(duplicate(&what, both(first)).at(argument.span));
            }
            self.options.take(name, argument)?;
            self.options_at.push((name.clone(), call.span));
        }
        Ok(())
    }
}
