use std::path::Path;

use hanji_protocol::answer::Refusal;
use unicode_segmentation::UnicodeSegmentation;

use super::characters::{can_be_seen, is_a_symbol, is_hidden};

const MOST_CHARACTERS: usize = 80;
const MOST_BYTES: usize = 1_024;

pub fn name_from_a_person(given: &str) -> Result<Option<String>, Refusal> {
    let name = without_hidden_characters(given);
    if !name.chars().any(can_be_seen) {
        return Ok(None);
    }
    if start_that_fits(&name) == name {
        Ok(Some(name))
    } else {
        Err(Refusal::NameTooLong)
    }
}

pub fn name_from_a_title(title: &str) -> Option<String> {
    let title = without_hidden_characters(title);
    let name =
        title.trim_start_matches(|character| !can_be_seen(character) || is_a_symbol(character));
    Some(start_that_fits(name)).filter(|name| !name.is_empty())
}

pub fn name_of_the_program(program: &str) -> String {
    let file = Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program);
    start_that_fits(&without_hidden_characters(file))
}

pub fn without_hidden_characters(text: &str) -> String {
    text.chars()
        .filter(|character| !is_hidden(*character))
        .collect()
}

pub fn start_that_fits(name: &str) -> String {
    let mut start = String::new();
    for character in name.graphemes(true).take(MOST_CHARACTERS) {
        if start.len() + character.len() > MOST_BYTES {
            break;
        }
        start.push_str(character);
    }
    start
}
