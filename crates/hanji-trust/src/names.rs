use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

pub const MOST_CHARACTERS_OF_A_NAME: usize = 64;
pub const MOST_BYTES_OF_A_NAME: usize = 1_024;

#[must_use]
pub fn is_allowed(name: &str) -> bool {
    name.len() <= MOST_BYTES_OF_A_NAME
        && name.graphemes(true).count() <= MOST_CHARACTERS_OF_A_NAME
        && name.chars().any(can_be_seen)
}

#[must_use]
pub fn shown(name: &str) -> String {
    name.chars()
        .filter(|character| {
            !character.is_control()
                && !turns_the_direction(*character)
                && !breaks_a_line(*character)
        })
        .collect()
}

#[must_use]
pub fn are_the_same(one: &str, other: &str) -> bool {
    in_the_form_that_is_compared(one) == in_the_form_that_is_compared(other)
}

#[must_use]
pub fn in_the_form_that_is_compared(name: &str) -> String {
    let seen: String = name
        .chars()
        .filter(|character| !has_no_form(*character))
        .collect();
    in_composed_form(seen.trim())
}

#[must_use]
pub fn in_composed_form(text: &str) -> String {
    text.nfc().collect()
}

fn can_be_seen(character: char) -> bool {
    !has_no_form(character) && !character.is_whitespace()
}

fn turns_the_direction(character: char) -> bool {
    matches!(
        character,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn breaks_a_line(character: char) -> bool {
    matches!(character, '\u{2028}' | '\u{2029}')
}

fn has_no_form(character: char) -> bool {
    character.is_control()
        || turns_the_direction(character)
        || breaks_a_line(character)
        || matches!(
            character,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180B}'..='\u{180F}'
                | '\u{200B}'..='\u{200D}'
                | '\u{2060}'..='\u{2065}'
                | '\u{206A}'..='\u{206F}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFFB}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E0FFF}'
        )
}
