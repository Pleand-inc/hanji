use std::collections::HashSet;

use hanji_lisp::{Data, Kind};
use hanji_protocol::terminal::{BlockedBy, Status};

use crate::complaint::{Complaint, found, unknown};
use crate::numbers::{data_of, length_in};
use crate::pipe::shape::Size;
use crate::pipe::told::Appearance;
use crate::view::{
    Condition, Connection, TerminalOfATab, text, word, word_of, word_of_a_connection,
    word_of_a_kind, word_of_an_appearance,
};

const MOST_POINTS_OF_A_WINDOW: f32 = 10_000.0;
const SIZE_OF_A_WINDOW: Size = Size {
    width: 1_200.0,
    height: 800.0,
};
const DEVICE: &str = "이 컴퓨터";
const FOLDER_OF_A_TAB: &str = "~/";
const FIRST_FILE_OF_A_PERSON: &str = "~/.config/hanji/init.scm";
const APPEARANCES: [&str; 2] = [
    word_of_an_appearance(Appearance::Light),
    word_of_an_appearance(Appearance::Dark),
];
const CONNECTIONS: [&str; 2] = [
    word_of_a_connection(Connection::Attached),
    word_of_a_connection(Connection::Lost),
];
const CONDITIONS: [&str; 3] = [
    Condition::Running.word(),
    Condition::Ended.word(),
    Condition::Off.word(),
];
const STATUSES: [&str; 5] = [
    word_of(Status::Idle),
    word_of(Status::Working),
    word_of(Status::Done),
    word_of(Status::Blocked),
    word_of(Status::Error),
];
const KINDS: [&str; 3] = [
    word_of_a_kind(BlockedBy::Permission),
    word_of_a_kind(BlockedBy::Question),
    word_of_a_kind(BlockedBy::Auth),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Allows {
    Tabs,
    Window,
    Number,
    Points { least: f32, most: f32 },
    Text,
    Boolean,
    OneOf(&'static [&'static str]),
}

impl Allows {
    fn written(self) -> String {
        match self {
            Self::Tabs => "a list of tables".to_owned(),
            Self::Window => "a table".to_owned(),
            Self::Number => "an integer from 1".to_owned(),
            Self::Points { least, most } => format!("points from {least} to {most}"),
            Self::Text => "a string".to_owned(),
            Self::Boolean => "#t or #f".to_owned(),
            Self::OneOf(words) => words.join(" or "),
        }
    }

    fn read(self, data: &Data) -> Result<Option<Data>, Complaint> {
        Ok(match self {
            Self::Tabs => {
                if let Data::List(tabs) = data {
                    Some(tabs_in(tabs)?)
                } else {
                    None
                }
            }
            Self::Window => {
                let read = NAMES_OF_THE_WINDOW.read(data, |name, _| left_out_of_the_window(name));
                Some(Data::Table(read?))
            }
            Self::Number => matches!(data, Data::Integer(1..)).then(|| data.clone()),
            Self::Points { least, most } => length_in(data)
                .filter(|points| (least..=most).contains(points))
                .map(data_of),
            Self::Text => {
                if let Data::Text(held) = data {
                    Some(text(held))
                } else {
                    None
                }
            }
            Self::Boolean => matches!(data, Data::Boolean(_)).then(|| data.clone()),
            Self::OneOf(words) => {
                let is_one = matches!(data, Data::Symbol(held) if words.contains(&held.as_str()));
                is_one.then(|| data.clone())
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Entry {
    name: &'static str,
    allows: Allows,
    or_false: bool,
}

const fn entry(name: &'static str, allows: Allows) -> Entry {
    Entry {
        name,
        allows,
        or_false: false,
    }
}

const fn entry_or_false(name: &'static str, allows: Allows) -> Entry {
    Entry {
        or_false: true,
        ..entry(name, allows)
    }
}

const fn points(least: f32, most: f32) -> Allows {
    Allows::Points { least, most }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Names {
    whose: &'static str,
    entries: &'static [Entry],
}

const NAMES_OF_THE_VIEW: Names = Names {
    whose: "the view",
    entries: &[
        entry(":tabs", Allows::Tabs),
        entry_or_false(":selected", Allows::Number),
        entry(":focus", Allows::OneOf(&TerminalOfATab::WORDS)),
        entry(":window", Allows::Window),
        entry(":appearance", Allows::OneOf(&APPEARANCES)),
        entry(":connection", Allows::OneOf(&CONNECTIONS)),
        entry(":device", Allows::Text),
        entry(":font-size", points(6.0, 72.0)),
        entry(":first-file", Allows::Text),
        entry(":settings", Allows::Boolean),
    ],
};

const NAMES_OF_THE_WINDOW: Names = Names {
    whose: "the window of the view",
    entries: &[
        entry(":width", points(480.0, MOST_POINTS_OF_A_WINDOW)),
        entry(":height", points(320.0, MOST_POINTS_OF_A_WINDOW)),
        entry(":focused", Allows::Boolean),
    ],
};

const NAMES_OF_A_TAB: Names = Names {
    whose: "a tab of the view",
    entries: &[
        entry(":id", Allows::Number),
        entry(":name", Allows::Text),
        entry(":folder", Allows::Text),
        entry(":place", Allows::Text),
        entry(":condition", Allows::OneOf(&CONDITIONS)),
        entry_or_false(":status", Allows::OneOf(&STATUSES)),
        entry_or_false(":kind", Allows::OneOf(&KINDS)),
        entry(":seen", Allows::Boolean),
        entry_or_false(":message", Allows::Text),
        entry(":drawer", Allows::Boolean),
    ],
};

impl Names {
    fn read(
        self,
        given: &Data,
        left_out: impl Fn(&str, &[(String, Data)]) -> Data,
    ) -> Result<Vec<(String, Data)>, Complaint> {
        let whose = self.whose;
        let Data::Table(held) = given else {
            return Err(
                Complaint::new(Kind::Value, format!("{whose} is written as no table"))
                    .expecting("a table")
                    .finding(found(given)),
            );
        };
        let known: Vec<String> = self
            .entries
            .iter()
            .map(|entry| entry.name.to_owned())
            .collect();
        if let Some((name, _)) = held.iter().find(|(name, _)| !known.contains(name)) {
            return Err(unknown(&format!("value of {whose}"), (name, &known)));
        }
        let mut entries = Vec::new();
        for entry in self.entries {
            let value = match given.entry(entry.name) {
                Some(data) => self.value_of(*entry, data)?,
                None => left_out(entry.name, &entries),
            };
            entries.push((entry.name.to_owned(), value));
        }
        Ok(entries)
    }

    fn value_of(self, entry: Entry, data: &Data) -> Result<Data, Complaint> {
        if entry.or_false && *data == Data::Boolean(false) {
            return Ok(Data::Boolean(false));
        }
        entry.allows.read(data)?.ok_or_else(|| {
            let ending = if entry.or_false { " or #f" } else { "" };
            Complaint::new(
                Kind::Value,
                format!("`{}` of {} takes no such value", entry.name, self.whose),
            )
            .expecting(format!("{}{ending}", entry.allows.written()))
            .finding(found(data))
        })
    }
}

fn tabs_in(given: &[Data]) -> Result<Data, Complaint> {
    let mut numbers = HashSet::new();
    let mut tabs = Vec::new();
    for (place, tab) in (1..).zip(given) {
        let tab = Data::Table(NAMES_OF_A_TAB.read(tab, |name, _| left_out_of_a_tab(name, place))?);
        if let Some(Data::Integer(number)) = tab.entry(":id")
            && !numbers.insert(*number)
        {
            return Err(Complaint::new(
                Kind::Value,
                format!("two tabs of the view have the `:id` {number}"),
            )
            .expecting("an `:id` of its own for each tab")
            .finding(format!("a second {number}")));
        }
        tabs.push(tab);
    }
    Ok(Data::List(tabs))
}

fn left_out_of_a_tab(name: &str, place: i64) -> Data {
    match name {
        ":id" => Data::Integer(place),
        ":name" => text(&format!("탭 {place}")),
        ":folder" => text(FOLDER_OF_A_TAB),
        ":place" => text(""),
        ":condition" => word(Condition::Running.word()),
        _ => Data::Boolean(false),
    }
}

fn left_out_of_the_window(name: &str) -> Data {
    match name {
        ":width" => data_of(SIZE_OF_A_WINDOW.width),
        ":height" => data_of(SIZE_OF_A_WINDOW.height),
        _ => Data::Boolean(true),
    }
}

fn left_out_of_the_view(name: &str, before: &[(String, Data)]) -> Data {
    match name {
        ":tabs" => Data::List(Vec::new()),
        ":selected" => tabs_of(before)
            .first()
            .and_then(|tab| tab.entry(":id"))
            .cloned()
            .unwrap_or(Data::Boolean(false)),
        ":focus" => word(TerminalOfATab::Agent.word()),
        ":window" => Data::Table(
            NAMES_OF_THE_WINDOW
                .entries
                .iter()
                .map(|entry| (entry.name.to_owned(), left_out_of_the_window(entry.name)))
                .collect(),
        ),
        ":appearance" => word(word_of_an_appearance(Appearance::Light)),
        ":connection" => word(word_of_a_connection(Connection::Attached)),
        ":device" => text(DEVICE),
        ":first-file" => text(FIRST_FILE_OF_A_PERSON),
        _ => Data::Boolean(false),
    }
}

fn value_in(entries: &[(String, Data)], name: &str) -> Option<Data> {
    let mut entries = entries.iter();
    let held = entries.find(|(held, _)| held == name);
    held.map(|(_, value)| value.clone())
}

fn tabs_of(entries: &[(String, Data)]) -> Vec<Data> {
    if let Some(Data::List(tabs)) = value_in(entries, ":tabs") {
        tabs
    } else {
        Vec::new()
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct WrittenView {
    entries: Vec<(String, Data)>,
    pub appearance: Appearance,
    pub size: Size,
    pub is_the_drawer_open: bool,
}

impl WrittenView {
    pub fn of(given: &Data) -> Result<Self, Complaint> {
        let entries = NAMES_OF_THE_VIEW.read(given, left_out_of_the_view)?;
        let selected = value_in(&entries, ":selected").unwrap_or(Data::Boolean(false));
        let tabs = tabs_of(&entries);
        let shown = tabs.iter().find(|tab| tab.entry(":id") == Some(&selected));
        if shown.is_none() && !(tabs.is_empty() && selected == Data::Boolean(false)) {
            return Err(Complaint::new(
                Kind::Value,
                "`:selected` of the view names none of its tabs",
            )
            .expecting("the `:id` of a tab, or #f without a tab")
            .finding(found(&selected)));
        }
        let is_the_drawer_open =
            shown.and_then(|tab| tab.entry(":drawer")) == Some(&Data::Boolean(true));
        let window = value_in(&entries, ":window");
        let side = |name: &str| window.as_ref()?.entry(name).and_then(length_in);
        let is_dark = value_in(&entries, ":appearance")
            == Some(word(word_of_an_appearance(Appearance::Dark)));
        Ok(Self {
            appearance: if is_dark {
                Appearance::Dark
            } else {
                Appearance::Light
            },
            size: Size {
                width: side(":width").unwrap_or(SIZE_OF_A_WINDOW.width),
                height: side(":height").unwrap_or(SIZE_OF_A_WINDOW.height),
            },
            is_the_drawer_open,
            entries,
        })
    }

    #[must_use]
    pub fn data(&self, appearance: Appearance, font_size: f32) -> Data {
        let entries = self.entries.iter();
        Data::Table(
            entries
                .map(|(name, value)| {
                    let value = match (name.as_str(), value) {
                        (":appearance", _) => word(word_of_an_appearance(appearance)),
                        (":font-size", Data::Boolean(false)) => data_of(font_size),
                        _ => value.clone(),
                    };
                    (name.clone(), value)
                })
                .collect(),
        )
    }
}
