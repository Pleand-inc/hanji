#![cfg(test)]

use hanji_configuration::keys::Combination;
use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::told::{Key, KeyPhase, Modifier, ModifierKey, Modifiers, Told};
use hanji_window::happening::MovedKey;
use hanji_window::places_of_the_keys::Place;
use hanji_window::said::Said;
use hanji_window::typing::{Held, Struck, Typing};

const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_HANGUL: u16 = 0x15;

const LEFT_SHIFT: u16 = 56;
const RIGHT_SHIFT: u16 = 60;
const LEFT_CONTROL: u16 = 59;
const RIGHT_CONTROL: u16 = 62;
const LEFT_OPTION: u16 = 58;
const RIGHT_OPTION: u16 = 61;

const NOTHING: Held = Held {
    shift: false,
    control: false,
    alt: false,
};
const SHIFT: Held = Held {
    shift: true,
    ..NOTHING
};
const CONTROL: Held = Held {
    control: true,
    ..NOTHING
};
const ALT: Held = Held {
    alt: true,
    ..NOTHING
};
const ALT_AND_SHIFT: Held = Held {
    control: false,
    ..ALL_THREE
};
const CONTROL_AND_ALT: Held = Held {
    shift: false,
    ..ALL_THREE
};
const CONTROL_AND_SHIFT: Held = Held {
    alt: false,
    ..ALL_THREE
};
const ALL_THREE: Held = Held {
    shift: true,
    control: true,
    alt: true,
};

const EACH_WAY_TO_HOLD: [Held; 8] = [
    NOTHING,
    SHIFT,
    CONTROL,
    ALT,
    ALT_AND_SHIFT,
    CONTROL_AND_ALT,
    CONTROL_AND_SHIFT,
    ALL_THREE,
];

const A: (char, u8) = ('A', 0x1E);
const T: (char, u8) = ('T', 0x14);
const W: (char, u8) = ('W', 0x11);
const COMMA: (char, u8) = (',', 0x33);
const BRACKET: (char, u8) = (']', 0x1B);

fn moved(virtual_key: u16, place: Place, phase: KeyPhase) -> MovedKey {
    MovedKey {
        virtual_key,
        place,
        phase,
        times: 1,
    }
}

fn letter_key((letter, scan_code): (char, u8), phase: KeyPhase, held: Held) -> Struck {
    let virtual_key = u16::try_from(u32::from(letter)).unwrap();
    Struck {
        key: moved(virtual_key, Place::of(scan_code, false), phase),
        letter: Some(letter),
        held,
    }
}

fn modifier_key((virtual_key, place): (u16, Place), phase: KeyPhase, held: Held) -> Struck {
    Struck {
        key: moved(virtual_key, place, phase),
        letter: None,
        held,
    }
}

fn shift(phase: KeyPhase, held_after_it: Held) -> Struck {
    modifier_key((VK_SHIFT, Place::of(0x2A, false)), phase, held_after_it)
}

fn control(phase: KeyPhase, held_after_it: Held) -> Struck {
    modifier_key((VK_CONTROL, Place::of(0x1D, false)), phase, held_after_it)
}

fn alt(phase: KeyPhase, held_after_it: Held) -> Struck {
    modifier_key((VK_MENU, Place::of(0x38, false)), phase, held_after_it)
}

fn told(code: u16, modifiers: &[Modifier]) -> Said {
    Said::ModifierKey(ModifierKey {
        code,
        modifiers_after_it: Modifiers::of(modifiers),
    })
}

fn said_of(struck: &[Struck]) -> Vec<Said> {
    let mut typing = Typing::default();
    struck
        .iter()
        .flat_map(|struck| typing.strike(struck))
        .collect()
}

fn only_key(said: &[Said]) -> &Key {
    match said {
        [Said::Key(key)] => key,
        other => panic!("one key was awaited, and {other:?} was said"),
    }
}

fn pressed_without_a_character(key: (char, u8), held: Held) -> Key {
    let mut typing = Typing::default();
    typing.strike(&letter_key(key, KeyPhase::Press, held));
    only_key(&typing.settle()).clone()
}

fn pressed_with_the_character(key: (char, u8), held: Held, character: char) -> Key {
    let mut typing = Typing::default();
    typing.strike(&letter_key(key, KeyPhase::Press, held));
    let unit = u16::try_from(u32::from(character)).unwrap();
    only_key(&typing.take_a_character(unit)).clone()
}

#[test]
fn control_and_shift_are_cmd_and_alt_is_shift_beside_them_alone() {
    let bits_of_each: [(Held, &[Modifier]); 8] = [
        (NOTHING, &[]),
        (SHIFT, &[Modifier::Shift]),
        (CONTROL, &[Modifier::Control]),
        (ALT, &[Modifier::Option]),
        (ALT_AND_SHIFT, &[Modifier::Option, Modifier::Shift]),
        (CONTROL_AND_ALT, &[Modifier::Control, Modifier::Option]),
        (CONTROL_AND_SHIFT, &[Modifier::Command]),
        (ALL_THREE, &[Modifier::Command, Modifier::Shift]),
    ];
    for (held, modifiers) in bits_of_each {
        assert_eq!(held.told(), Modifiers::of(modifiers), "{held:?}");
        let key = pressed_without_a_character(T, held);
        assert_eq!(key.modifiers, Modifiers::of(modifiers), "{held:?}");
    }
}

#[test]
fn a_key_of_a_configuration_that_names_cmd_is_pressed_with_control_and_shift() {
    let keys = [
        (T, CONTROL_AND_SHIFT, "cmd+t"),
        (COMMA, CONTROL_AND_SHIFT, "cmd+,"),
        (BRACKET, ALL_THREE, "cmd+shift+]"),
    ];
    for (key, held, written) in keys {
        let pressed = Combination::pressed(&pressed_without_a_character(key, held));
        assert_eq!(pressed, Some(Combination::written(written).unwrap()));
    }
}

#[test]
fn a_key_that_names_cmd_with_opt_or_with_ctrl_is_pressed_by_nothing() {
    for written in ["cmd+opt+w", "cmd+ctrl+w"] {
        let without_keys = Combination::written(written).unwrap();
        for held in EACH_WAY_TO_HOLD {
            let pressed = Combination::pressed(&pressed_without_a_character(W, held));
            assert_ne!(pressed, Some(without_keys), "{held:?}");
        }
    }
}

#[test]
fn a_key_of_cmd_has_no_text_whatever_character_windows_gives_for_it() {
    for character in ['\u{14}', 't'] {
        let key = pressed_with_the_character(T, CONTROL_AND_SHIFT, character);
        assert_eq!(key.text, "");
        assert_eq!(key.modifiers, Modifiers::of(&[Modifier::Command]));
    }
}

#[test]
fn a_letter_of_alt_gr_with_shift_is_a_text_at_its_press_and_no_key_of_cmd_at_its_release() {
    let mut typing = Typing::default();
    typing.strike(&letter_key(A, KeyPhase::Press, ALL_THREE));
    let pressed = typing.take_a_character(0x0104);
    assert_eq!(only_key(&pressed).text, "Ą");
    assert_eq!(
        only_key(&pressed).modifiers,
        Modifiers::of(&[Modifier::Shift])
    );
    let released = typing.strike(&letter_key(A, KeyPhase::Release, ALL_THREE));
    assert_eq!(
        only_key(&released).modifiers,
        Modifiers::of(&[Modifier::Shift])
    );
}

#[test]
fn a_key_is_one_of_cmd_again_after_it_gave_a_letter_of_alt_gr() {
    let mut typing = Typing::default();
    typing.strike(&letter_key(A, KeyPhase::Press, ALL_THREE));
    typing.take_a_character(0x0104);
    typing.strike(&letter_key(A, KeyPhase::Press, ALL_THREE));
    let said = typing.strike(&letter_key(A, KeyPhase::Release, ALL_THREE));
    let of_cmd = Modifiers::of(&[Modifier::Command, Modifier::Shift]);
    match said.as_slice() {
        [Said::Key(pressed), Said::Key(released)] => {
            assert_eq!([pressed.modifiers, released.modifiers], [of_cmd; 2]);
        }
        other => panic!("two keys were awaited, and {other:?} was said"),
    }
}

#[test]
fn control_then_shift_are_four_keys_of_modifiers() {
    let said = said_of(&[
        control(KeyPhase::Press, CONTROL),
        shift(KeyPhase::Press, CONTROL_AND_SHIFT),
        shift(KeyPhase::Release, CONTROL),
        control(KeyPhase::Release, NOTHING),
    ]);
    let expected = [
        told(LEFT_CONTROL, &[Modifier::Control]),
        told(LEFT_SHIFT, &[Modifier::Command]),
        told(LEFT_SHIFT, &[Modifier::Control]),
        told(LEFT_CONTROL, &[]),
    ];
    assert_eq!(said, expected);
}

#[test]
fn alt_is_told_as_option_and_as_shift_beside_control_and_shift() {
    let alone = said_of(&[alt(KeyPhase::Press, ALT), alt(KeyPhase::Release, NOTHING)]);
    let expected = [
        told(LEFT_OPTION, &[Modifier::Option]),
        told(LEFT_OPTION, &[]),
    ];
    assert_eq!(alone, expected);

    let beside_the_two = said_of(&[
        alt(KeyPhase::Press, ALL_THREE),
        alt(KeyPhase::Release, CONTROL_AND_SHIFT),
    ]);
    let expected = [
        told(LEFT_OPTION, &[Modifier::Command, Modifier::Shift]),
        told(LEFT_OPTION, &[Modifier::Command]),
    ];
    assert_eq!(beside_the_two, expected);
}

#[test]
fn a_modifier_that_is_held_is_not_told_again() {
    let said = said_of(&[
        control(KeyPhase::Press, CONTROL),
        control(KeyPhase::Repeat, CONTROL),
    ]);
    assert_eq!(said, [told(LEFT_CONTROL, &[Modifier::Control])]);
}

#[test]
fn the_modifiers_of_the_right_have_their_own_numbers() {
    let keys = [
        (VK_SHIFT, Place::of(0x36, false), RIGHT_SHIFT),
        (VK_CONTROL, Place::of(0x1D, true), RIGHT_CONTROL),
        (VK_MENU, Place::of(0x38, true), RIGHT_OPTION),
    ];
    for (virtual_key, place, code) in keys {
        let said = said_of(&[modifier_key(
            (virtual_key, place),
            KeyPhase::Release,
            NOTHING,
        )]);
        assert_eq!(said, [told(code, &[])]);
    }
}

#[test]
fn the_key_for_hangul_at_the_place_of_the_right_alt_is_no_modifier() {
    let hangul = modifier_key((VK_HANGUL, Place::of(0x38, true)), KeyPhase::Press, NOTHING);
    assert_eq!(said_of(&[hangul]), []);
}

#[test]
fn a_key_that_waits_for_its_letter_is_told_before_the_modifier_that_comes_after_it() {
    let said = said_of(&[
        letter_key(T, KeyPhase::Press, CONTROL_AND_SHIFT),
        shift(KeyPhase::Release, CONTROL),
    ]);
    match said.as_slice() {
        [Said::Key(key), Said::ModifierKey(_)] => {
            assert_eq!(key.modifiers, Modifiers::of(&[Modifier::Command]));
        }
        other => panic!("a key and a modifier were awaited, and {other:?} was said"),
    }
}

#[test]
fn a_window_that_is_left_while_a_modifier_is_held_tells_once_that_none_is_held() {
    let mut typing = Typing::default();
    typing.strike(&control(KeyPhase::Press, CONTROL));
    typing.strike(&shift(KeyPhase::Press, CONTROL_AND_SHIFT));
    assert_eq!(typing.leave(CONTROL_AND_SHIFT), [told(LEFT_SHIFT, &[])]);
    assert_eq!(typing.leave(NOTHING), []);
}

#[test]
fn a_window_that_is_left_goes_by_what_it_told_and_by_what_windows_says_is_held() {
    let mut told_before = Typing::default();
    told_before.strike(&alt(KeyPhase::Press, ALT));
    assert_eq!(told_before.leave(NOTHING), [told(LEFT_OPTION, &[])]);

    let held_since_another_window = [
        (SHIFT, LEFT_SHIFT),
        (CONTROL, LEFT_CONTROL),
        (ALT, LEFT_OPTION),
    ];
    for (held, code) in held_since_another_window {
        assert_eq!(Typing::default().leave(held), [told(code, &[])]);
    }
}

#[test]
fn a_window_that_is_left_after_the_last_release_tells_no_modifier() {
    let mut typing = Typing::default();
    typing.strike(&alt(KeyPhase::Press, ALT));
    typing.strike(&alt(KeyPhase::Release, NOTHING));
    typing.strike(&letter_key(T, KeyPhase::Press, NOTHING));
    assert_eq!(only_key(&typing.leave(NOTHING)).code, 0x11);
}

#[test]
fn the_app_reads_the_key_of_a_modifier() {
    let key = ModifierKey {
        code: 258,
        modifiers_after_it: Modifiers::of(&[Modifier::Command, Modifier::Shift]),
    };
    let mut incoming = Incoming::default();
    incoming.add(&Said::ModifierKey(key).message().unwrap());
    let message = incoming.message().unwrap().unwrap();
    assert_eq!(Told::read(&message).unwrap(), Told::ModifierKey(key));
}
