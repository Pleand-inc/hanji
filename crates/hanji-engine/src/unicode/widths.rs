use super::facts::{Boundary, Width, facts_of};

pub const TEXT_SELECTOR: char = '\u{FE0E}';
pub const EMOJI_SELECTOR: char = '\u{FE0F}';
const IGNORABLE_AND_SHOWN: [char; 4] = ['\u{AD}', '\u{115F}', '\u{3164}', '\u{FFA0}'];

#[must_use]
pub fn cells_of(cluster: &[char]) -> u8 {
    let Some(first) = cluster.first() else {
        return 0;
    };
    cluster
        .iter()
        .zip(cluster.iter().skip(1))
        .fold(cells_alone(*first).max(1), |cells, (last, next)| {
            cells_set_by((*last, *next)).unwrap_or(cells)
        })
}

#[must_use]
pub fn cells_set_by((last, next): (char, char)) -> Option<u8> {
    match next {
        EMOJI_SELECTOR if takes_a_selector(last) => Some(2),
        TEXT_SELECTOR if takes_a_selector(last) => Some(1),
        next => (cells_alone(next) == 2).then_some(2),
    }
}

#[must_use]
pub fn cells_alone(character: char) -> u8 {
    let facts = facts_of(character);
    let is_dropped = facts.is_ignorable && !IGNORABLE_AND_SHOWN.contains(&character);
    let takes_cells = !is_dropped && !joins_what_is_before_it(facts.boundary);
    match facts.width {
        Width::EmojiByDefault => 2,
        Width::Wide => u8::from(takes_cells) * 2,
        Width::Narrow => u8::from(takes_cells),
    }
}

#[must_use]
pub fn is_dropped_alone(character: char) -> bool {
    facts_of(character).is_ignorable && !IGNORABLE_AND_SHOWN.contains(&character)
}

#[must_use]
pub fn takes_a_selector(base: char) -> bool {
    facts_of(base).takes_a_selector
}

fn joins_what_is_before_it(boundary: Boundary) -> bool {
    [
        Boundary::Extend,
        Boundary::Joiner,
        Boundary::SpacingMark,
        Boundary::Vowel,
        Boundary::Trailing,
    ]
    .contains(&boundary)
}
