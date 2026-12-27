#![cfg(test)]

use hanji_app::keys::table::letter_of_the_us_layout;
use hanji_app::keys::{Forms, bytes_of};
use hanji_configuration::pipe::told::{Key, KeyPhase, Modifier};
use hanji_window::happening::MovedKey;
use hanji_window::places_of_the_keys::Place;
use hanji_window::said::Said;
use hanji_window::typing::{Held, Struck, Typing};

fn key_at(place: Place, held: Held) -> Key {
    let struck = Struck {
        key: MovedKey {
            virtual_key: 0,
            place,
            phase: KeyPhase::Press,
            times: 1,
        },
        letter: None,
        held,
    };
    match Typing::default().strike(&struck).as_slice() {
        [Said::Key(key)] => key.clone(),
        other => panic!("one key was awaited, and {other:?} was said"),
    }
}

fn bytes_at(place: Place, held: Held) -> String {
    String::from_utf8(bytes_of(&key_at(place, held), Forms::default())).unwrap()
}

#[test]
fn the_places_of_the_letters_have_the_numbers_that_the_app_knows() {
    let rows = [
        (0x02, "1234567890-="),
        (0x10, "qwertyuiop[]"),
        (0x1E, "asdfghjkl;'`"),
        (0x2B, "\\zxcvbnm,./"),
    ];
    for (first, letters) in rows {
        for (scan_code, letter) in (first..).zip(letters.chars()) {
            let number = Place::of(scan_code, false).number().unwrap();
            assert_eq!(letter_of_the_us_layout(number), Some(letter));
        }
    }
}

#[test]
fn a_key_without_a_letter_gives_the_program_its_bytes() {
    let keys = [
        (0x01, false, "\x1B"),
        (0x0F, false, "\t"),
        (0x1C, false, "\r"),
        (0x0E, false, "\x7F"),
        (0x53, true, "\x1B[3~"),
        (0x47, true, "\x1B[H"),
        (0x4F, true, "\x1B[F"),
        (0x49, true, "\x1B[5~"),
        (0x51, true, "\x1B[6~"),
        (0x48, true, "\x1B[A"),
        (0x50, true, "\x1B[B"),
        (0x4D, true, "\x1B[C"),
        (0x4B, true, "\x1B[D"),
        (0x52, true, "\x1B[2~"),
        (0x1C, true, "\r"),
        (0x3B, false, "\x1BOP"),
        (0x3C, false, "\x1BOQ"),
        (0x3D, false, "\x1BOR"),
        (0x3E, false, "\x1BOS"),
        (0x3F, false, "\x1B[15~"),
        (0x40, false, "\x1B[17~"),
        (0x41, false, "\x1B[18~"),
        (0x42, false, "\x1B[19~"),
        (0x43, false, "\x1B[20~"),
        (0x44, false, "\x1B[21~"),
        (0x57, false, "\x1B[23~"),
        (0x58, false, "\x1B[24~"),
    ];
    for (scan_code, is_extended, bytes) in keys {
        let place = Place::of(scan_code, is_extended);
        assert_eq!(bytes_at(place, Held::default()), bytes, "{place:?}");
    }
}

#[test]
fn the_keys_of_the_keypad_have_the_signs_that_the_app_gives_them() {
    let keys = [
        (0x47, "7"),
        (0x48, "8"),
        (0x49, "9"),
        (0x4A, "-"),
        (0x4B, "4"),
        (0x4C, "5"),
        (0x4D, "6"),
        (0x4E, "+"),
        (0x4F, "1"),
        (0x50, "2"),
        (0x51, "3"),
        (0x52, "0"),
        (0x53, "."),
        (0x37, "*"),
    ];
    for (scan_code, sign) in keys {
        let place = Place::of(scan_code, false);
        assert_eq!(bytes_at(place, Held::default()), sign, "{place:?}");
    }
    assert_eq!(bytes_at(Place::of(0x35, true), Held::default()), "/");
}

#[test]
fn each_of_the_three_bits_reaches_the_app_and_no_other() {
    let tab = Place::of(0x0F, false);
    let shift = Held {
        shift: true,
        ..Held::default()
    };
    assert_eq!(bytes_at(tab, shift), "\x1B[Z");
    let held = [
        (shift, Modifier::Shift),
        (
            Held {
                control: true,
                ..Held::default()
            },
            Modifier::Control,
        ),
        (
            Held {
                alt: true,
                ..Held::default()
            },
            Modifier::Option,
        ),
    ];
    let modifiers = [
        Modifier::Shift,
        Modifier::Control,
        Modifier::Option,
        Modifier::Command,
    ];
    for (held, own) in held {
        let told = key_at(tab, held).modifiers;
        for modifier in modifiers {
            assert_eq!(told.hold(modifier), modifier == own, "{own:?}");
        }
    }
}
