use std::cmp::Ordering;

use super::symbols::SYMBOLS;

const BLANK_OF_BRAILLE: char = '\u{2800}';

pub fn is_hidden(character: char) -> bool {
    character.is_control() || breaks_a_line(character) || turns_the_direction(character)
}

pub fn can_be_seen(character: char) -> bool {
    !character.is_whitespace() && !has_no_form(character)
}

pub fn is_a_symbol(character: char) -> bool {
    SYMBOLS
        .binary_search_by(|(first, last)| {
            if *last < character {
                Ordering::Less
            } else if *first > character {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}

pub fn breaks_a_line(character: char) -> bool {
    matches!(
        character,
        '\n' | '\u{000B}' | '\u{000C}' | '\r' | '\u{0085}' | '\u{2028}' | '\u{2029}'
    )
}

fn turns_the_direction(character: char) -> bool {
    matches!(
        character,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn has_no_form(character: char) -> bool {
    character == BLANK_OF_BRAILLE || is_ignorable_by_default(character)
}

fn is_ignorable_by_default(character: char) -> bool {
    matches!(
        character,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF0}'..='\u{FFF8}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
}
