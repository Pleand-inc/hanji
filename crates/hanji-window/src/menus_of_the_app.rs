use std::ops::Range;

use hanji_configuration::pipe::order::MenuEntry;
use hanji_configuration::shown_keys::ShownKey;

use crate::choosing::text_of_an_item;

const BITS_THAT_WINDOWS_KEEPS: usize = 0xF;
const STEP_ABOVE_THESE_BITS: u32 = 0x10;
const NUMBERS_BELOW_THOSE_OF_WINDOWS: Range<u32> = STEP_ABOVE_THESE_BITS..0xF000;

#[must_use]
pub fn number_in_the_menu(number: u32) -> Option<u16> {
    let in_the_menu = number.checked_mul(STEP_ABOVE_THESE_BITS)?;
    u16::try_from(in_the_menu)
        .ok()
        .filter(|_| NUMBERS_BELOW_THOSE_OF_WINDOWS.contains(&in_the_menu))
}

#[must_use]
pub fn number_of_the_chosen_item(in_the_menu: usize) -> Option<u32> {
    let in_the_menu = u32::try_from(in_the_menu & !BITS_THAT_WINDOWS_KEEPS).ok()?;
    NUMBERS_BELOW_THOSE_OF_WINDOWS
        .contains(&in_the_menu)
        .then(|| in_the_menu.checked_div(STEP_ABOVE_THESE_BITS))
        .flatten()
}

#[must_use]
pub fn text_with_its_key(entry: &MenuEntry) -> String {
    let text = text_of_an_item(&entry.title);
    let key = ShownKey {
        sign: entry.key.clone(),
        held: entry.modifiers,
    };
    match key.on_windows().filter(|_| !entry.key.is_empty()) {
        Some(key) => format!("{text}\t{}", text_of_an_item(&key)),
        None => text,
    }
}
