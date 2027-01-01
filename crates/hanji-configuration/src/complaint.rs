use hanji_lisp::{Data, Failure, Kind, Objection, Place, Span};

use crate::names::nearest_to;

const MOST_LETTERS_OF_A_FOUND_TEXT: usize = 60;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Complaint {
    kind: Kind,
    message: String,
    expected: String,
    found: String,
    span: Option<Span>,
    first_set_at: Option<Box<Place>>,
}

impl Complaint {
    #[must_use]
    pub fn new(kind: Kind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            expected: String::new(),
            found: String::new(),
            span: None,
            first_set_at: None,
        }
    }

    #[must_use]
    pub fn first_set_at(self, place: Place) -> Self {
        Self {
            first_set_at: Some(Box::new(place)),
            ..self
        }
    }

    #[must_use]
    pub fn place_of_the_first(&self) -> Option<&Place> {
        self.first_set_at.as_deref()
    }

    #[must_use]
    pub fn expecting(self, expected: impl Into<String>) -> Self {
        Self {
            expected: expected.into(),
            ..self
        }
    }

    #[must_use]
    pub fn finding(self, found: impl Into<String>) -> Self {
        Self {
            found: found.into(),
            ..self
        }
    }

    #[must_use]
    pub fn at(self, span: Span) -> Self {
        Self {
            span: Some(span),
            ..self
        }
    }

    #[must_use]
    pub fn or_at(self, span: Span) -> Self {
        Self {
            span: self.span.or(Some(span)),
            ..self
        }
    }

    pub fn failure(self, place_of: impl Fn(Span) -> Place) -> Failure {
        Failure {
            kind: self.kind,
            place: place_of(self.span.unwrap_or_default()),
            first_set_at: self.first_set_at.map(|place| *place),
            message: self.message,
            expected: self.expected,
            found: self.found,
            nearest: None,
            calls: Vec::new(),
        }
    }
}

impl From<Complaint> for Objection {
    fn from(complaint: Complaint) -> Self {
        Self {
            kind: complaint.kind,
            message: complaint.message,
            expected: complaint.expected,
            found: complaint.found,
            span: complaint.span,
        }
    }
}

#[must_use]
pub fn unknown(what: &str, (name, known): (&str, &[String])) -> Complaint {
    let told = found_word(name);
    let complaint = Complaint::new(Kind::Value, format!("no {what} `{told}` is there"))
        .finding(format!("`{told}`"));
    match nearest_to(name, known) {
        Some(nearest) => Complaint {
            message: format!("{}; the nearest one is `{nearest}`", complaint.message),
            ..complaint
        }
        .expecting(format!("`{nearest}`")),
        None => complaint.expecting(format!("the name of a {what}")),
    }
}

#[must_use]
pub fn given_twice(property: &str) -> Complaint {
    Complaint::new(Kind::Arguments, format!("`{property}` is given twice"))
        .expecting(format!("`{property}` once"))
        .finding("a second one")
}

#[must_use]
pub fn without_a_value(property: &str) -> Complaint {
    Complaint::new(Kind::Arguments, format!("`{property}` has no value"))
        .expecting(format!("a value after `{property}`"))
        .finding("the end of the call")
}

#[must_use]
pub fn found(data: &Data) -> String {
    match data {
        Data::Boolean(true) => "#t".to_owned(),
        Data::Boolean(false) => "#f".to_owned(),
        Data::Integer(integer) => integer.to_string(),
        Data::Decimal(decimal) => format!("{decimal:?}"),
        Data::Symbol(word) => found_word(word),
        Data::Text(text) => found_text(text),
        Data::List(_) => "a list".to_owned(),
        Data::Table(_) => "a table".to_owned(),
        Data::Object(_) => "a node or a percentage".to_owned(),
        Data::Function(_) => "a function".to_owned(),
        Data::Refusal(reason) => format!("a refusal with the reason {reason}"),
        Data::Other(text) => text.clone(),
    }
}

fn start_of(text: &str) -> String {
    text.chars().take(MOST_LETTERS_OF_A_FOUND_TEXT).collect()
}

fn found_word(word: &str) -> String {
    let start = start_of(word);
    if start.len() < word.len() {
        format!("{start}…")
    } else {
        start
    }
}

fn found_text(text: &str) -> String {
    let start = start_of(text);
    if start.len() < text.len() {
        format!("a string that begins with {start:?}")
    } else {
        format!("{text:?}")
    }
}
