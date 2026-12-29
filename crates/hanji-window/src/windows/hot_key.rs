use winsafe::{HWND, co};

use super::keyboard::letter_of;
use crate::quick_terminal::keys::{Form, HoldsKeys, Refusal};
use crate::typing::{Held, LetterOfAKey};

const KEYS_WITH_A_LETTER: [co::VK; 64] = [
    co::VK::CHAR_A,
    co::VK::CHAR_B,
    co::VK::CHAR_C,
    co::VK::CHAR_D,
    co::VK::CHAR_E,
    co::VK::CHAR_F,
    co::VK::CHAR_G,
    co::VK::CHAR_H,
    co::VK::CHAR_I,
    co::VK::CHAR_J,
    co::VK::CHAR_K,
    co::VK::CHAR_L,
    co::VK::CHAR_M,
    co::VK::CHAR_N,
    co::VK::CHAR_O,
    co::VK::CHAR_P,
    co::VK::CHAR_Q,
    co::VK::CHAR_R,
    co::VK::CHAR_S,
    co::VK::CHAR_T,
    co::VK::CHAR_U,
    co::VK::CHAR_V,
    co::VK::CHAR_W,
    co::VK::CHAR_X,
    co::VK::CHAR_Y,
    co::VK::CHAR_Z,
    co::VK::CHAR_0,
    co::VK::CHAR_1,
    co::VK::CHAR_2,
    co::VK::CHAR_3,
    co::VK::CHAR_4,
    co::VK::CHAR_5,
    co::VK::CHAR_6,
    co::VK::CHAR_7,
    co::VK::CHAR_8,
    co::VK::CHAR_9,
    co::VK::OEM_1,
    co::VK::OEM_PLUS,
    co::VK::OEM_COMMA,
    co::VK::OEM_MINUS,
    co::VK::OEM_PERIOD,
    co::VK::OEM_2,
    co::VK::OEM_3,
    co::VK::OEM_4,
    co::VK::OEM_5,
    co::VK::OEM_6,
    co::VK::OEM_7,
    co::VK::OEM_8,
    co::VK::OEM_102,
    co::VK::NUMPAD0,
    co::VK::NUMPAD1,
    co::VK::NUMPAD2,
    co::VK::NUMPAD3,
    co::VK::NUMPAD4,
    co::VK::NUMPAD5,
    co::VK::NUMPAD6,
    co::VK::NUMPAD7,
    co::VK::NUMPAD8,
    co::VK::NUMPAD9,
    co::VK::MULTIPLY,
    co::VK::ADD,
    co::VK::SUBTRACT,
    co::VK::DECIMAL,
    co::VK::DIVIDE,
];
const KEYS_WITH_A_NAME: [co::VK; 33] = [
    co::VK::RETURN,
    co::VK::TAB,
    co::VK::SPACE,
    co::VK::ESCAPE,
    co::VK::BACK,
    co::VK::DELETE,
    co::VK::UP,
    co::VK::DOWN,
    co::VK::LEFT,
    co::VK::RIGHT,
    co::VK::HOME,
    co::VK::END,
    co::VK::PRIOR,
    co::VK::NEXT,
    co::VK::F1,
    co::VK::F2,
    co::VK::F3,
    co::VK::F4,
    co::VK::F5,
    co::VK::F6,
    co::VK::F7,
    co::VK::F8,
    co::VK::F9,
    co::VK::F10,
    co::VK::F11,
    co::VK::F13,
    co::VK::F14,
    co::VK::F15,
    co::VK::F16,
    co::VK::F17,
    co::VK::F18,
    co::VK::F19,
    co::VK::F20,
];

pub struct HotKeysOf<'a>(pub &'a HWND);

#[must_use]
pub fn layout_now() -> Vec<LetterOfAKey> {
    KEYS_WITH_A_LETTER
        .iter()
        .map(|key| LetterOfAKey {
            virtual_key: key.raw(),
            letter: letter_of(key.raw()),
        })
        .collect()
}

fn key_numbered(virtual_key: u16) -> Option<co::VK> {
    KEYS_WITH_A_LETTER
        .into_iter()
        .chain(KEYS_WITH_A_NAME)
        .find(|key| key.raw() == virtual_key)
}

fn modifiers_of(held: Held) -> co::MOD {
    [
        (held.shift, co::MOD::SHIFT),
        (held.control, co::MOD::CONTROL),
        (held.alt, co::MOD::ALT),
    ]
    .into_iter()
    .filter(|(is_held, _)| *is_held)
    .fold(co::MOD::NOREPEAT, |all, (_, modifier)| all | modifier)
}

impl HoldsKeys for HotKeysOf<'_> {
    fn take(&mut self, number: i32, form: Form) -> Result<(), Refusal> {
        let key = key_numbered(form.virtual_key).ok_or(Refusal::Other)?;
        self.0
            .RegisterHotKey(number, modifiers_of(form.held), key)
            .map_err(|cause| {
                if cause == co::ERROR::HOTKEY_ALREADY_REGISTERED {
                    Refusal::AnotherProgramHasIt
                } else {
                    Refusal::Other
                }
            })
    }

    fn give_back(&mut self, number: i32) {
        self.0.UnregisterHotKey(number).unwrap_or_else(drop);
    }
}
