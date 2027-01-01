use std::ops::Range;

use hanji_engine::unicode::{Form, form_of, joins};

const FAMILY_OF_THE_SIGNS: &str = "Segoe UI Symbol";
const FAMILY_OF_THE_EMOJI: &str = "Segoe UI Emoji";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sign {
    pub place: Range<usize>,
    pub character: char,
    pub form: Form,
}

fn clusters_of(text: &str) -> Vec<(usize, Vec<char>)> {
    let mut clusters: Vec<(usize, Vec<char>)> = Vec::new();
    for (place, character) in text.char_indices() {
        match clusters.last_mut() {
            Some((_, cluster)) if joins(cluster, character) => cluster.push(character),
            Some(_) | None => clusters.push((place, vec![character])),
        }
    }
    clusters
}

#[must_use]
pub fn signs_in(text: &str) -> Vec<Sign> {
    if text.is_ascii() {
        return Vec::new();
    }
    clusters_of(text)
        .into_iter()
        .filter_map(|(start, cluster)| {
            let bytes: usize = cluster.iter().copied().map(char::len_utf8).sum();
            Some(Sign {
                place: start..start + bytes,
                character: *cluster.first()?,
                form: form_of(&cluster)?,
            })
        })
        .filter(|sign| sign.form == Form::Emoji || !sign.character.is_ascii())
        .collect()
}

#[must_use]
pub fn other_family_for(
    sign: &Sign,
    families: &[String],
    has_a_glyph: impl Fn(&str, char) -> bool,
) -> Option<String> {
    match sign.form {
        Form::Emoji => Some(FAMILY_OF_THE_EMOJI.to_owned()),
        Form::Text => {
            let has_it = |family: &String| has_a_glyph(family, sign.character);
            match families.iter().position(has_it) {
                Some(0) => None,
                Some(place) => families.get(place).cloned(),
                None => Some(FAMILY_OF_THE_SIGNS.to_owned()),
            }
        }
    }
}
