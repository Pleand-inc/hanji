use std::fmt;
use std::ops::RangeInclusive;
use std::str::Utf8Error;

use serde::Deserialize;

use crate::held::{Held, Others};

#[derive(Debug)]
pub enum NoCatalogue {
    NotUtf8(Utf8Error),
    NotTheObject(serde_json::Error),
    AnotherKey(String),
}

impl fmt::Display for NoCatalogue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the file is no catalogue: ")?;
        match self {
            Self::NotUtf8(cause) => write!(formatter, "it is no text in UTF-8: {cause}"),
            Self::NotTheObject(cause) => write!(formatter, "{cause}"),
            Self::AnotherKey(key) => write!(formatter, "it holds the key `{key}`"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    Proposed,
    Ready,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum About {
    Input,
    Meaning,
    Accessibility,
    Text,
    Look,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Head {
    pub number: Held<String>,
    pub name: Held<String>,
    pub korean_name: Held<String>,
    pub standing: Held<Standing>,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Sentence {
    pub text: Held<String>,
    pub points: Held<Vec<String>>,
    #[serde(flatten)]
    pub others: Others,
}

pub type Sentences = Held<Vec<Sentence>>;
pub type Numbers = Held<Vec<String>>;

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Service {
    #[serde(flatten)]
    pub head: Head,
    pub who: Held<Sentence>,
    pub what: Held<Sentence>,
    pub screens: Numbers,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Screen {
    #[serde(flatten)]
    pub head: Head,
    #[serde(rename = "where")]
    pub place: Held<Sentence>,
    pub patterns: Numbers,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Step {
    pub target: Held<String>,
    pub input: Held<String>,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Scenario {
    #[serde(flatten)]
    pub head: Head,
    pub wants: Held<Sentence>,
    pub steps: Held<Vec<Step>>,
    pub patterns: Numbers,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Slot {
    pub name: Held<String>,
    pub holds: Numbers,
    pub allows: Numbers,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Structure {
    pub sentences: Sentences,
    pub tokens: Numbers,
    pub slots: Held<Vec<Slot>>,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Behavior {
    pub sentences: Sentences,
    pub takes: Numbers,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Checks {
    pub alone: Sentences,
    pub joined: Sentences,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Piece {
    #[serde(flatten)]
    pub head: Head,
    pub function: Held<Option<String>>,
    pub examples: Held<Vec<String>>,
    pub summary: Held<Sentence>,
    pub structure: Held<Structure>,
    #[serde(rename = "use")]
    pub usage: Sentences,
    pub content: Sentences,
    pub states: Sentences,
    pub behavior: Held<Behavior>,
    pub accessibility: Sentences,
    pub user_must_keep: Sentences,
    pub checks: Held<Checks>,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SharedRule {
    #[serde(flatten)]
    pub head: Head,
    pub about: Held<About>,
    pub text: Held<Sentence>,
    pub criterion: Held<String>,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Token {
    pub name: Held<String>,
    #[serde(rename = "use")]
    pub usage: Held<String>,
    pub stands_on: Held<Vec<String>>,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct JoiningRule {
    #[serde(flatten)]
    pub head: Head,
    pub text: Held<Sentence>,
    pub joins: Numbers,
    #[serde(flatten)]
    pub others: Others,
}

#[derive(Clone, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalogue {
    pub services: Vec<Service>,
    pub screens: Vec<Screen>,
    pub scenarios: Vec<Scenario>,
    pub patterns: Vec<Piece>,
    pub components: Vec<Piece>,
    pub shared_rules: Vec<SharedRule>,
    pub tokens: Vec<Token>,
    pub joining_rules: Vec<JoiningRule>,
    #[serde(flatten)]
    others: Others,
}

impl Catalogue {
    pub fn read(bytes: &[u8]) -> Result<Self, NoCatalogue> {
        let text = str::from_utf8(bytes).map_err(NoCatalogue::NotUtf8)?;
        let catalogue = serde_json::from_str::<Self>(text).map_err(NoCatalogue::NotTheObject)?;
        match catalogue.others.keys().next() {
            Some(key) => Err(NoCatalogue::AnotherKey(key.clone())),
            None => Ok(catalogue),
        }
    }

    #[must_use]
    pub fn component(&self, number: &str) -> Option<&Piece> {
        let mut components = self.components.iter();
        components.find(|component| component.head.has_the_number(number))
    }
}

const SYLLABLES_OF_HANGUL: RangeInclusive<char> = '\u{ac00}'..='\u{d7a3}';
const OTHER_LETTERS_OF_HANGUL: [RangeInclusive<char>; 5] = [
    '\u{1100}'..='\u{11ff}',
    '\u{3130}'..='\u{318f}',
    '\u{a960}'..='\u{a97f}',
    '\u{d7b0}'..='\u{d7ff}',
    '\u{ffa0}'..='\u{ffdc}',
];

fn is_a_syllable_of_hangul(letter: char) -> bool {
    SYLLABLES_OF_HANGUL.contains(&letter)
}

fn is_of_hangul(letter: char) -> bool {
    let mut others = OTHER_LETTERS_OF_HANGUL.iter();
    is_a_syllable_of_hangul(letter) || others.any(|letters| letters.contains(&letter))
}

impl Head {
    #[must_use]
    pub fn has_an_english_name(&self) -> bool {
        let name = self.name.value();
        name.is_some_and(|name| !name.is_empty() && !name.contains(is_of_hangul))
    }

    #[must_use]
    pub fn has_the_number(&self, number: &str) -> bool {
        self.number.value().is_some_and(|held| held == number)
    }

    #[must_use]
    pub fn name_in_hangul(&self) -> Option<&str> {
        let name = self.korean_name.value()?;
        name.contains(is_a_syllable_of_hangul)
            .then_some(name.as_str())
    }
}

impl Slot {
    #[must_use]
    pub fn told(&self) -> &str {
        self.name.value().map_or_default(String::as_str)
    }
}

impl Piece {
    #[must_use]
    pub fn defined_function(&self) -> Option<&str> {
        self.function.value()?.as_deref()
    }

    #[must_use]
    pub fn tokens(&self) -> &[String] {
        let structure = self.structure.value();
        structure.map_or_default(|structure| structure.tokens.items())
    }

    #[must_use]
    pub fn slots(&self) -> &[Slot] {
        let structure = self.structure.value();
        structure.map_or_default(|structure| structure.slots.items())
    }

    #[must_use]
    pub fn takes(&self) -> Option<&[String]> {
        let takes = self.behavior.value()?.takes.value()?;
        Some(takes)
    }

    #[must_use]
    pub fn names_of_examples(&self) -> Vec<String> {
        let Some(name) = self.head.name_in_hangul() else {
            return Vec::new();
        };
        let states = self.examples.items().iter();
        states.map(|state| format!("{name}/{state}")).collect()
    }
}
