use std::fmt;

use crate::catalogue::{About, Catalogue, Head, Piece, Sentence, Standing, Token};
use crate::entry_fault::EntryFault;
use crate::lists::ListName;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    pub list: ListName,
    pub place: usize,
    pub number: Option<String>,
    pub name: Option<String>,
}

impl Entry {
    pub(crate) fn of((list, place): (ListName, usize), head: &Head) -> Self {
        Self {
            list,
            place,
            number: head.number.value().cloned(),
            name: head.name.value().cloned(),
        }
    }

    pub(crate) fn of_a_token(place: usize, token: &Token) -> Self {
        let list = ListName::Tokens;
        let name = token.name.value();
        Self {
            list,
            place,
            number: name.map(|name| format!("{}-{name}", list.letter())),
            name: name.cloned(),
        }
    }
}

impl fmt::Display for Entry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = self.list.key();
        match (&self.number, &self.name) {
            (Some(number), Some(name)) => write!(formatter, "{number} ({name})"),
            (Some(number), None) => formatter.write_str(number),
            (None, Some(name)) => write!(formatter, "{name} of `{list}`"),
            (None, None) => write!(formatter, "the entry {} of `{list}`", self.place),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Named {
    Screens,
    Patterns,
    Components,
    PatternsAndComponents,
    Meanings,
    Tokens,
}

impl Named {
    #[must_use]
    pub fn lists(self) -> &'static [ListName] {
        match self {
            Self::Screens => &[ListName::Screens],
            Self::Patterns => &[ListName::Patterns],
            Self::Components => &[ListName::Components],
            Self::PatternsAndComponents => &[ListName::Patterns, ListName::Components],
            Self::Meanings => &[ListName::SharedRules],
            Self::Tokens => &[ListName::Tokens],
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Field {
    pub key: String,
    pub names: Named,
    pub numbers: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct ReadEntry {
    pub entry: Entry,
    pub standing: Option<Standing>,
    pub about: Option<About>,
    pub faults: Vec<EntryFault>,
    pub fields: Vec<Field>,
    pub sentences: Vec<Sentence>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Entries {
    pub all: Vec<ReadEntry>,
}

impl Entries {
    #[must_use]
    pub fn with_the_number(&self, number: &str) -> Option<&ReadEntry> {
        let mut entries = self.all.iter();
        entries.find(|read| read.entry.number.as_deref() == Some(number))
    }
}

impl Catalogue {
    #[must_use]
    pub fn pieces(&self) -> Vec<(Entry, &Piece)> {
        let patterns = (1..).zip(&self.patterns);
        let components = (1..).zip(&self.components);
        let patterns = patterns.map(|(place, piece)| ((ListName::Patterns, place), piece));
        let components = components.map(|(place, piece)| ((ListName::Components, place), piece));
        patterns
            .chain(components)
            .map(|(place, piece)| (Entry::of(place, &piece.head), piece))
            .collect()
    }

    #[must_use]
    pub fn entries(&self) -> Entries {
        let services = (1..).zip(&self.services);
        let screens = (1..).zip(&self.screens);
        let scenarios = (1..).zip(&self.scenarios);
        let pieces = self.pieces().into_iter();
        let rules = (1..).zip(&self.shared_rules);
        let tokens = (1..).zip(&self.tokens);
        let joining = (1..).zip(&self.joining_rules);
        let all = services
            .map(|(place, service)| service.read(place))
            .chain(screens.map(|(place, screen)| screen.read(place)))
            .chain(scenarios.map(|(place, scenario)| scenario.read(place)))
            .chain(pieces.map(|(entry, piece)| piece.read((entry.list, entry.place))))
            .chain(rules.map(|(place, rule)| rule.read(place)))
            .chain(tokens.map(|(place, token)| token.read(place)))
            .chain(joining.map(|(place, rule)| rule.read(place)))
            .collect();
        Entries { all }
    }
}
