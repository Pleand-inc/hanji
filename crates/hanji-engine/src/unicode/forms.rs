use super::facts::{Width, facts_of};
use super::widths::{EMOJI_SELECTOR, TEXT_SELECTOR, takes_a_selector};

const JOINER: char = '\u{200D}';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Text,
    Emoji,
}

const fn makes_an_emoji(character: char) -> bool {
    matches!(
        character,
        EMOJI_SELECTOR | JOINER | '\u{1F3FB}'..='\u{1F3FF}'
    )
}

#[must_use]
pub fn form_of(cluster: &[char]) -> Option<Form> {
    let (base, behind_it) = cluster.split_first()?;
    if !takes_a_selector(*base) {
        return None;
    }
    match behind_it {
        [] if facts_of(*base).width == Width::EmojiByDefault => Some(Form::Emoji),
        [] | [TEXT_SELECTOR] => Some(Form::Text),
        _ if behind_it.iter().copied().any(makes_an_emoji) => Some(Form::Emoji),
        _ => None,
    }
}
