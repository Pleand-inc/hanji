use hanji_configuration::pipe::told::{KeyPhase, ModifierKey, Modifiers};

use crate::happening::MovedKey;
use crate::typing::{Held, Struck};

const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;

const LEFT_SHIFT: u16 = 0x38;
const RIGHT_SHIFT: u16 = 0x3C;
const LEFT_CONTROL: u16 = 0x3B;
const RIGHT_CONTROL: u16 = 0x3E;
const LEFT_OPTION: u16 = 0x3A;
const RIGHT_OPTION: u16 = 0x3D;

#[derive(Debug, Default)]
pub struct ModifierKeys {
    last_told: Option<ModifierKey>,
}

#[must_use]
pub fn number_of_a_modifier(key: MovedKey) -> Option<u16> {
    let (left, right) = match key.virtual_key {
        VK_SHIFT => (LEFT_SHIFT, RIGHT_SHIFT),
        VK_CONTROL => (LEFT_CONTROL, RIGHT_CONTROL),
        VK_MENU => (LEFT_OPTION, RIGHT_OPTION),
        _ => return None,
    };
    Some(if key.place.is_of_a_right_modifier() {
        right
    } else {
        left
    })
}

fn number_of_one_that_is_held(held: Held) -> Option<u16> {
    [
        (held.shift, LEFT_SHIFT),
        (held.control, LEFT_CONTROL),
        (held.alt, LEFT_OPTION),
    ]
    .into_iter()
    .find(|(is_held, _)| *is_held)
    .map(|(_, number)| number)
}

impl ModifierKeys {
    pub fn strike(&mut self, code: u16, struck: &Struck) -> Option<ModifierKey> {
        if struck.key.phase == KeyPhase::Repeat {
            return None;
        }
        self.last_told = Some(ModifierKey {
            code,
            modifiers_after_it: struck.held.told(),
        });
        self.last_told
    }

    pub fn let_go(&mut self, held: Held) -> Option<ModifierKey> {
        let none = Modifiers::default();
        let told_as_held = self
            .last_told
            .take()
            .filter(|key| key.modifiers_after_it != none);
        let code = told_as_held
            .map(|key| key.code)
            .or_else(|| number_of_one_that_is_held(held))?;
        Some(ModifierKey {
            code,
            modifiers_after_it: none,
        })
    }
}
