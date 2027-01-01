use std::fmt;

use hanji_lisp_rules::Group;

use crate::failure::Fault;
use crate::foreign::{Answer, answer_to, nearest_to};
use crate::names::{Names, Symbol};
use crate::natives::table::{FORMS, TABLES};
use crate::natives::{FormName, Native};
use crate::offer::Offer;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Meaning {
    Form(FormName),
    Native(u16),
    Offered(u16),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Described {
    pub name: String,
    pub arguments: String,
    pub gives: String,
    pub allowed: Group,
    pub sentence: String,
    pub example: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotALanguage {
    NameTwice(String),
    TooManyNames,
}

impl fmt::Display for NotALanguage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NameTwice(name) => write!(formatter, "the name {name} is offered twice"),
            Self::TooManyNames => formatter.write_str("the app offers too many names"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Hint {
    Nearest(String),
    InsteadOfAnotherLisp(String),
    ToldOfAnotherLisp(String),
    None,
}

impl Hint {
    pub(crate) fn nearest(&self) -> Option<Box<str>> {
        match self {
            Self::Nearest(name) => Some(name.as_str().into()),
            Self::InsteadOfAnotherLisp(_) | Self::ToldOfAnotherLisp(_) | Self::None => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Counted {
    pub native: Native,
    pub least: usize,
    pub most: Option<usize>,
}

#[derive(Clone, Default, Debug)]
pub struct Language {
    names: Names,
    meanings: Vec<Meaning>,
    natives: Vec<Counted>,
    descriptions: Vec<Described>,
    offers: Vec<Offer>,
    objects: Vec<String>,
}

fn described(texts: [&str; 5]) -> Described {
    let [name, arguments, gives, sentence, example] = texts.map(str::to_owned);
    Described {
        name,
        arguments,
        gives,
        allowed: Group::Everywhere,
        sentence,
        example,
    }
}

impl Language {
    pub fn with(offers: Vec<Offer>, objects: Vec<String>) -> Result<Self, NotALanguage> {
        let mut language = Self::default();
        for (form, texts) in FORMS {
            language.add(Meaning::Form(form), described(texts))?;
            if form == FormName::Load
                && let Some(load) = language.descriptions.last_mut()
            {
                load.allowed = Group::Loading;
            }
        }
        for (native, (least, most), texts) in TABLES.iter().copied().flatten().copied() {
            let index = number_of_the_next(&language.natives)?;
            language.natives.push(Counted {
                native,
                least,
                most,
            });
            language.add(Meaning::Native(index), described(texts))?;
        }
        for offer in offers {
            let index = number_of_the_next(&language.offers)?;
            let description = Described {
                name: offer.name.clone(),
                arguments: offer.shape.written(),
                gives: offer.gives.clone(),
                allowed: offer.allowed,
                sentence: offer.sentence.clone(),
                example: offer.example.clone(),
            };
            language.offers.push(offer);
            language.add(Meaning::Offered(index), description)?;
        }
        language.objects = objects;
        Ok(language)
    }

    fn add(&mut self, meaning: Meaning, description: Described) -> Result<(), NotALanguage> {
        if self.names.symbol_of(&description.name).is_some() {
            return Err(NotALanguage::NameTwice(description.name));
        }
        if self.names.add(&description.name).is_err() {
            return Err(NotALanguage::TooManyNames);
        }
        self.meanings.push(meaning);
        self.descriptions.push(description);
        Ok(())
    }

    #[must_use]
    pub fn names(&self) -> &[Described] {
        &self.descriptions
    }

    #[must_use]
    pub fn hint_for(&self, unknown: &str) -> Hint {
        self.hint_among(unknown, Vec::new())
    }

    pub(crate) fn hint_among(&self, unknown: &str, others: Vec<String>) -> Hint {
        match answer_to(unknown) {
            Some(Answer::Instead(replacement)) => {
                return Hint::InsteadOfAnotherLisp(replacement.to_owned());
            }
            Some(Answer::Told(statement)) => {
                return Hint::ToldOfAnotherLisp(statement.to_owned());
            }
            None => {}
        }
        let known = self
            .descriptions
            .iter()
            .map(|description| description.name.clone());
        nearest_to(unknown, known.chain(others)).map_or(Hint::None, Hint::Nearest)
    }

    pub(crate) fn names_to_begin_with(&self) -> Names {
        self.names.clone()
    }

    pub(crate) fn meaning_of(&self, symbol: Symbol) -> Option<Meaning> {
        self.meanings.get(symbol.position()).copied()
    }

    pub(crate) fn native(&self, index: u16) -> Result<Counted, Fault> {
        self.natives
            .get(usize::from(index))
            .copied()
            .ok_or_else(|| Fault::internal("a function of the language"))
    }

    pub(crate) fn index_of(&self, native: Native) -> Result<u16, Fault> {
        self.natives
            .iter()
            .zip(0..)
            .find(|(counted, _)| counted.native == native)
            .map(|(_, index)| index)
            .ok_or_else(|| Fault::internal("a function of the language"))
    }

    pub(crate) fn offer(&self, index: u16) -> Result<&Offer, Fault> {
        self.offers
            .get(usize::from(index))
            .ok_or_else(|| Fault::internal("a function of the app"))
    }

    pub(crate) fn name_of_a_native(&self, index: u16) -> String {
        self.name_after(FORMS.len() + usize::from(index))
    }

    pub(crate) fn name_of_an_offer(&self, index: u16) -> String {
        self.name_after(FORMS.len() + self.natives.len() + usize::from(index))
    }

    fn name_after(&self, position: usize) -> String {
        self.descriptions
            .get(position)
            .map_or_default(|description| description.name.clone())
    }

    pub(crate) fn name_of_an_object(&self, kind: u16) -> String {
        self.objects
            .get(usize::from(kind))
            .cloned()
            .unwrap_or_default()
    }
}

fn number_of_the_next<Held>(held: &[Held]) -> Result<u16, NotALanguage> {
    u16::try_from(held.len()).map_or(Err(NotALanguage::TooManyNames), Ok)
}
