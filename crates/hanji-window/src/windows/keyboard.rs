use winsafe::{GetKeyState, MapVirtualKey, co};

use crate::happening::MovedKey;
use crate::places_of_the_keys::Place;
use crate::typing::{Held, Struck};

const BIT_OF_A_DEAD_KEY: u32 = 0x8000_0000;

#[must_use]
pub fn struck_now(key: MovedKey) -> Struck {
    Struck {
        key: MovedKey {
            place: if key.place.is_told() {
                key.place
            } else {
                place_of(key.virtual_key)
            },
            ..key
        },
        letter: letter_of(key.virtual_key),
        held: held_now(),
    }
}

#[must_use]
pub fn held_now() -> Held {
    Held {
        shift: is_held(co::VK::SHIFT),
        control: is_held(co::VK::CONTROL),
        alt: is_held(co::VK::MENU),
    }
}

fn is_held(virtual_key: co::VK) -> bool {
    let (is_down, _) = GetKeyState(virtual_key);
    is_down
}

fn place_of(virtual_key: u16) -> Place {
    let scan_code = MapVirtualKey(virtual_key.into(), co::MAPVK::VK_TO_VSC_EX);
    let [scan_code, beginning, _, _] = scan_code.to_le_bytes();
    Place::of(scan_code, beginning != 0)
}

fn letter_of(virtual_key: u16) -> Option<char> {
    let letter = MapVirtualKey(virtual_key.into(), co::MAPVK::VK_TO_CHAR);
    char::from_u32(letter & !BIT_OF_A_DEAD_KEY).filter(|letter| *letter != '\0')
}
