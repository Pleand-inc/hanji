mod building;
mod loading;
mod running;

use hanji_lisp::{Group, Language, NotALanguage, Offer, Parameter, Shape, Takes};

pub const NODE: u16 = 0;
pub const PERCENTAGE: u16 = 1;
pub const KIBIBYTE: usize = 1_024;
pub const MOST_BYTES_OF_DATA: usize = 64 * KIBIBYTE;
pub const MOST_BYTES_OF_A_TEXT_IN_A_TREE: usize = 4 * KIBIBYTE;

pub fn language() -> Result<Language, NotALanguage> {
    let objects = vec!["a node".to_owned(), "a percentage".to_owned()];
    Language::with(all(), objects)
}

#[must_use]
pub fn all() -> Vec<Offer> {
    [loading::offers(), building::offers(), running::offers()].concat()
}

#[must_use]
pub fn names_of_the_options() -> [&'static str; 14] {
    loading::properties_of_the_options().map(|(name, _)| name)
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
