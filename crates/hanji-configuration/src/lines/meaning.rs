mod keys;
mod options;
mod settings;
mod tokens;
mod words;

use hanji_lisp::{Data, Kind, Place};

use crate::complaint::Complaint;
use crate::keys::WrittenKey;
use crate::lines::left_out::LeftOut;
use crate::lines::reading::{Line, Word};
use crate::terminal::colors::Rgb;

pub(super) use options::{OFF, ON};
use words::{check_that_no_quotes_hold, told, wrong_count};

const FIRST_WORDS: &str = "`set`, `bind`, `unbind` or `look`";

#[derive(Clone, PartialEq, Debug)]
pub enum TakenByAnOption {
    Folder,
    Command,
    CommandOrOff,
    Texts,
    Switch,
    Number { least: f64, most: f64 },
    Percentage { least: f64, most: f64 },
    OneOf(Vec<String>),
    RelayOrOff,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TakenByAToken {
    Color,
    Number { least: f64, most: f64 },
    Percentage { least: f64, most: f64 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TakenByAColor {
    Color,
    ColorOrOff,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Names {
    pub options: Vec<(String, TakenByAnOption)>,
    pub tokens: Vec<(String, TakenByAToken)>,
    pub colors: Vec<(String, TakenByAColor)>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ValueOfAToken {
    Colors { light: String, dark: String },
    Number(Data),
    Percentage(Data),
}

#[derive(Clone, PartialEq, Debug)]
pub struct ArgumentOfAKey {
    pub data: Data,
    pub place: Place,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    SetsAnOption {
        name: String,
        value: Data,
    },
    SetsAToken {
        name: String,
        value: ValueOfAToken,
    },
    SetsAColor {
        name: String,
        light: Option<Rgb>,
        dark: Option<Rgb>,
    },
    Binds {
        key: Word,
        command: Word,
        arguments: Vec<ArgumentOfAKey>,
    },
    Unbinds {
        key: Word,
    },
    NamesALook {
        name: String,
    },
}

#[derive(Clone, PartialEq, Debug)]
pub struct MeantLine {
    pub act: Act,
    pub starts_at: Place,
    pub named_at: Place,
}

impl MeantLine {
    #[must_use]
    pub fn what_it_sets(&self) -> String {
        match &self.act {
            Act::SetsAnOption { name, .. } => format!("the option `{name}`"),
            Act::SetsAToken { name, .. } => format!("the token `{name}`"),
            Act::SetsAColor { name, .. } => format!("the colour `{name}`"),
            Act::Binds { key, .. } | Act::Unbinds { key } => match WrittenKey::read(&key.text) {
                Ok(WrittenKey { combination, .. }) => format!("the key `{combination}`"),
                Err(_) => format!("the key `{}`", key.text),
            },
            Act::NamesALook { .. } => "the look".to_owned(),
        }
    }
}

fn is_the_name_of_a_look(text: &str) -> bool {
    text.bytes()
        .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'-')
}

fn look_in(line: &Line) -> Result<MeantLine, Box<LeftOut>> {
    let [name] = line.rest.as_slice() else {
        return Err(wrong_count(&line.first, (&line.rest, 1), "one name"));
    };
    check_that_no_quotes_hold(name, "the name of a look")?;
    if !is_the_name_of_a_look(&name.text) {
        return Err(LeftOut::at(
            &name.place,
            Complaint::new(Kind::Value, format!("{} is no name of a look", told(name)))
                .expecting("lowercase letters, digits and hyphens, as in `paper-2`")
                .finding(told(name)),
        ));
    }
    Ok(MeantLine {
        act: Act::NamesALook {
            name: name.text.clone(),
        },
        starts_at: line.first.place.clone(),
        named_at: name.place.clone(),
    })
}

pub fn meaning_of(line: &Line, names: &Names) -> Result<MeantLine, Box<LeftOut>> {
    let first = &line.first;
    check_that_no_quotes_hold(first, FIRST_WORDS)?;
    match first.text.as_str() {
        "set" => settings::setting_in(line, names),
        "bind" => keys::binding_in(line),
        "unbind" => keys::unbinding_in(line),
        "look" => look_in(line),
        _ => Err(LeftOut::at(
            &first.place,
            Complaint::new(
                Kind::UnknownName,
                format!("no line starts with {}", told(first)),
            )
            .expecting(FIRST_WORDS)
            .finding(told(first)),
        )),
    }
}
