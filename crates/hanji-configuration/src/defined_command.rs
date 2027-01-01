use std::ops::RangeInclusive;

use hanji_lisp::{Argument, Call, Data, Kind};

use crate::complaint::{Complaint, found, given_twice, unknown, without_a_value};
use crate::declared_example::property_in;
use crate::definitions::{Defined, lost};

const CHARACTERS_OF_A_TITLE: RangeInclusive<usize> = 1..=80;
const TITLE: &str = ":title";

#[derive(Clone, PartialEq, Debug)]
pub struct DefinedCommand {
    pub name: String,
    pub title: Option<String>,
    pub defined: Defined,
}

fn is_a_title(text: &str) -> bool {
    CHARACTERS_OF_A_TITLE.contains(&text.chars().count())
        && !text.chars().any(char::is_control)
        && !text.trim().is_empty()
}

fn title_in(argument: &Argument) -> Result<String, Complaint> {
    let kind = match &argument.data {
        Data::Text(title) if is_a_title(title) => return Ok(title.clone()),
        Data::Text(_) => Kind::Value,
        Data::Symbol(_)
        | Data::Boolean(_)
        | Data::Integer(_)
        | Data::Decimal(_)
        | Data::List(_)
        | Data::Table(_)
        | Data::Object(_)
        | Data::Function(_)
        | Data::Refusal(_)
        | Data::Other(_) => Kind::Type,
    };
    Err(Complaint::new(kind, "a command takes no such title")
        .expecting(
            "a string of 1 to 80 characters that holds more than spaces, and no line end and no \
             control character",
        )
        .finding(found(&argument.data))
        .at(argument.span))
}

fn title_after(
    (name, value): (&Argument, Option<&Argument>),
    before: Option<&String>,
) -> Result<String, Complaint> {
    let word = property_in(name).unwrap_or_default();
    if word != TITLE {
        let known = [TITLE.to_owned()];
        return Err(unknown("property of a command", (word, &known)).at(name.span));
    }
    if before.is_some() {
        return Err(given_twice(TITLE).at(name.span));
    }
    title_in(value.ok_or_else(|| without_a_value(TITLE).at(name.span))?)
}

fn function_in(call: &Call, argument: Option<&Argument>) -> Result<Defined, Complaint> {
    let Some(argument) = argument else {
        return Err(Complaint::new(Kind::Arguments, "a command has no function")
            .expecting("a function as the last argument")
            .finding("the end of the call"));
    };
    if let Data::Function(function) = argument.data {
        Ok(Defined {
            function,
            span: call.span,
        })
    } else {
        Err(
            Complaint::new(Kind::Type, "a command is defined without a function")
                .expecting("a function")
                .finding(found(&argument.data))
                .at(argument.span),
        )
    }
}

impl DefinedCommand {
    pub fn of(call: &Call) -> Result<Self, Complaint> {
        let mut left = call.arguments.iter().peekable();
        let Some(Data::Symbol(name)) = left.next().map(|argument| &argument.data) else {
            return Err(lost(call));
        };
        let mut title = None;
        while let Some(property) = left.next_if(|argument| property_in(argument).is_some()) {
            title = Some(title_after((property, left.next()), title.as_ref())?);
        }
        let defined = function_in(call, left.next())?;
        if let Some(more) = left.next() {
            return Err(
                Complaint::new(Kind::Arguments, "a command ends with its function")
                    .expecting("nothing after the function")
                    .finding(found(&more.data))
                    .at(more.span),
            );
        }
        Ok(Self {
            name: name.clone(),
            title,
            defined,
        })
    }

    #[must_use]
    pub fn title_or_name(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.name)
    }
}
