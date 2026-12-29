use std::iter;
use std::ops::Range;

use hanji_configuration::pipe::order::MenuEntry;
use hanji_configuration::pipe::told::Modifiers;

use crate::choosing::text_of_an_item;
use crate::typing::Held;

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
    match written_key(&entry.key, entry.modifiers) {
        Some(key) => format!("{text}\t{key}"),
        None => text,
    }
}

fn written_key(key: &str, modifiers: Modifiers) -> Option<String> {
    let held = held_for(modifiers)?;
    let key = match key {
        "" => return None,
        " " => "Space".to_owned(),
        sign => text_of_an_item(&sign.to_uppercase()),
    };
    let names = [
        (held.control, "Ctrl"),
        (held.alt, "Alt"),
        (held.shift, "Shift"),
    ];
    let parts: Vec<&str> = names
        .into_iter()
        .filter(|(is_held, _)| *is_held)
        .map(|(_, name)| name)
        .chain(iter::once(key.as_str()))
        .collect();
    Some(parts.join("+"))
}

fn held_for(modifiers: Modifiers) -> Option<Held> {
    (0_u8..8)
        .map(|way| Held {
            shift: way & 1 != 0,
            control: way & 2 != 0,
            alt: way & 4 != 0,
        })
        .find(|held| held.told() == modifiers)
}
