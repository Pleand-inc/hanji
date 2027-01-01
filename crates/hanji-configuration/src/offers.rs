mod building;
mod loading;
mod running;

use hanji_lisp::{Group, Language, NotALanguage, Offer, Parameter, Shape, Takes};

pub const NODE: u16 = 0;
pub const PERCENTAGE: u16 = 1;
pub const GREATEST_LENGTH: u16 = 2;
pub const KIBIBYTE: usize = 1_024;
pub const MOST_BYTES_OF_DATA: usize = 64 * KIBIBYTE;
pub const MOST_BYTES_OF_A_TEXT_IN_A_TREE: usize = 4 * KIBIBYTE;

pub fn language() -> Result<Language, NotALanguage> {
    let objects = ["a node", "a percentage", "a greatest length"];
    Language::with(all(), objects.map(str::to_owned).to_vec())
}

#[must_use]
pub fn all() -> Vec<Offer> {
    [loading::offers(), building::offers(), running::offers()].concat()
}

#[must_use]
pub fn names_of_the_options() -> [&'static str; 21] {
    properties_of_the_options().map(|(name, _)| name)
}

pub(super) fn properties_of_the_options() -> [(&'static str, Takes); 21] {
    loading::properties_of_the_options()
}

pub(super) fn range_taken_by((offer, parameter): (&str, &str)) -> Option<(f64, f64)> {
    let mut offers = building::offers().into_iter();
    let shape = offers.find(|held| held.name == offer)?.shape;
    let mut parameters = shape.properties.into_iter().chain(shape.needed);
    if let Takes::Number { least, most } = parameters.find(|held| held.name == parameter)?.takes {
        Some((least, most))
    } else {
        None
    }
}

struct Texts {
    gives: &'static str,
    sentence: &'static str,
    example: &'static str,
}

fn offer((name, allowed): (&str, Group), shape: Shape, texts: &Texts) -> Offer {
    Offer {
        name: name.to_owned(),
        allowed,
        shape,
        gives: texts.gives.to_owned(),
        sentence: texts.sentence.to_owned(),
        example: texts.example.to_owned(),
    }
}

fn needing(needed: Vec<Parameter>) -> Shape {
    Shape {
        needed,
        ..Shape::default()
    }
}

fn one_of(words: &[&str]) -> Takes {
    Takes::OneOf(words.iter().map(|word| (*word).to_owned()).collect())
}

fn data() -> Takes {
    Takes::Data {
        most_bytes: MOST_BYTES_OF_DATA,
    }
}

fn number(least: f64, most: f64) -> Takes {
    Takes::Number { least, most }
}

fn any_integer() -> Takes {
    Takes::Integer {
        least: i64::MIN,
        most: i64::MAX,
    }
}

fn text(most_bytes: usize) -> Takes {
    Takes::Text { most_bytes }
}
