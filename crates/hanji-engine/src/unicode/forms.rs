use super::facts::{Width, facts_of};
use super::widths::{EMOJI_SELECTOR, TEXT_SELECTOR, takes_a_selector};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Text,
    Emoji,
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
        [EMOJI_SELECTOR] => Some(Form::Emoji),
        _ => None,
    }
}
