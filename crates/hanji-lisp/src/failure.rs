use std::fmt;

use crate::place::{Place, Span};
use crate::value::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Read,
    File,
    UnknownName,
    NotYetDefined,
    Duplicate,
    Arguments,
    Type,
    Value,
    Number,
    NotAllowedHere,
    Raised,
    LimitSteps,
    LimitDepth,
    LimitMemory,
    LimitWaiting,
    Internal,
}

impl Kind {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::File => "file",
            Self::UnknownName => "unknown-name",
            Self::NotYetDefined => "not-yet-defined",
            Self::Duplicate => "duplicate",
            Self::Arguments => "arguments",
            Self::Type => "type",
            Self::Value => "value",
            Self::Number => "number",
            Self::NotAllowedHere => "not-allowed-here",
            Self::Raised => "raised",
            Self::LimitSteps => "limit-steps",
            Self::LimitDepth => "limit-depth",
            Self::LimitMemory => "limit-memory",
            Self::LimitWaiting => "limit-waiting",
            Self::Internal => "internal",
        }
    }

    pub(crate) fn ends_the_evaluation(self) -> bool {
        match self {
            Self::LimitSteps
            | Self::LimitDepth
            | Self::LimitMemory
            | Self::LimitWaiting
            | Self::Internal => true,
            Self::Read
            | Self::File
            | Self::UnknownName
            | Self::NotYetDefined
            | Self::Duplicate
            | Self::Arguments
            | Self::Type
            | Self::Value
            | Self::Number
            | Self::NotAllowedHere
            | Self::Raised => false,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Caller {
    pub name: String,
    pub place: Place,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Failure {
    pub kind: Kind,
    pub place: Place,
    pub first_set_at: Option<Place>,
    pub message: String,
    pub expected: String,
    pub found: String,
    pub nearest: Option<String>,
    pub calls: Vec<Caller>,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}: {}", self.place, self.kind, self.message)?;
        if !self.expected.is_empty() {
            write!(formatter, "; expected {}", self.expected)?;
        }
        if !self.found.is_empty() {
            write!(formatter, "; found {}", self.found)?;
        }
        for caller in &self.calls {
            write!(formatter, "; in {} at {}", caller.name, caller.place)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cause {
    Language,
    Error { message_and_irritants: Value },
    Raise { value: Value },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Fault {
    pub kind: Kind,
    pub message: String,
    pub expected: String,
    pub found: String,
    pub nearest: Option<String>,
    pub cause: Cause,
    pub argument: Option<usize>,
}

impl Fault {
    pub fn new(kind: Kind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            expected: String::new(),
            found: String::new(),
            nearest: None,
            cause: Cause::Language,
            argument: None,
        }
    }

    pub fn internal(what: &str) -> Self {
        Self::new(
            Kind::Internal,
            format!("the evaluation lost {what}, which is a fault of hanji"),
        )
    }

    pub fn raised(cause: Cause) -> Self {
        Self {
            cause,
            ..Self::new(Kind::Raised, "")
        }
    }

    pub fn expecting(self, expected: impl Into<String>) -> Self {
        Self {
            expected: expected.into(),
            ..self
        }
    }

    pub fn finding(self, found: impl Into<String>) -> Self {
        Self {
            found: found.into(),
            ..self
        }
    }

    pub fn nearest_to(self, nearest: Option<String>) -> Self {
        Self { nearest, ..self }
    }

    pub fn saying(self, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..self
        }
    }

    pub fn at_argument(self, argument: usize) -> Self {
        Self {
            argument: Some(argument),
            ..self
        }
    }

    pub fn at(self, span: Span) -> Problem {
        Problem {
            kind: self.kind,
            span,
            message: self.message,
            expected: self.expected,
            found: self.found,
            nearest: self.nearest,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Problem {
    pub kind: Kind,
    pub span: Span,
    pub message: String,
    pub expected: String,
    pub found: String,
    pub nearest: Option<String>,
}

impl Problem {
    pub fn in_one_of(self, files: &[String]) -> Failure {
        Failure {
            kind: self.kind,
            place: self.span.in_one_of(files),
            first_set_at: None,
            message: self.message,
            expected: self.expected,
            found: self.found,
            nearest: self.nearest,
            calls: Vec::new(),
        }
    }
}

pub fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}
