#![cfg(test)]

use hanji_app::keys::{Forms, bytes_of, bytes_of_a_modifier, bytes_of_a_text};
use hanji_configuration::pipe::told::{Key, KeyPhase, Modifier, ModifierKey, Modifiers};
use hanji_protocol::screen::{Mode, Modes};

use crate::pressed_keys::{
    BACKSPACE, ENTER, ESCAPE, FIVE_OF_THE_KEYPAD, LEFT, LEFT_SHIFT, TAB, UP, control, letter,
    letter_key, named, released, repeated, with,
};
use crate::world::{World, modes, no_modes, tabs};

const SHIFT: &[Modifier] = &[Modifier::Shift];
const OPTION: &[Modifier] = &[Modifier::Option];
const CONTROL: &[Modifier] = &[Modifier::Control];
const CAPS_LOCK: &[Modifier] = &[Modifier::CapsLock];
const CODE_OF_I: u16 = 34;
const CODE_OF_N: u16 = 45;
const CODE_OF_THE_SLASH: u16 = 44;
const CODE_OF_THE_BRACKET: u16 = 33;

fn told(key: &Key, modes: Modes) -> String {
    let forms = Forms {
        modes,
        ..Forms::default()
    };
    String::from_utf8(bytes_of(key, forms)).unwrap()
}

fn told_without_a_mode(key: &Key) -> String {
    told(key, no_modes())
}

fn told_with_flags(keyboard_flags: u8, key: &Key) -> String {
    let modes = Modes {
        keyboard_flags,
        ..no_modes()
    };
    told(key, modes)
}

fn told_at_level_2(key: &Key) -> String {
    let modes = Modes {
        level_of_modify_other_keys: 2,
        ..no_modes()
    };
    told(key, modes)
}

fn told_where_option_types(key: &Key) -> String {
    let forms = Forms {
        option_is_alt: false,
        ..Forms::default()
    };
    String::from_utf8(bytes_of(key, forms)).unwrap()
}

#[test]
fn a_letter_is_its_text_and_with_control_its_control_byte() {
    assert_eq!(told_without_a_mode(&letter("a")), "a");
    assert_eq!(told_without_a_mode(&control("c")), "\u{3}");
}

#[test]
fn a_letter_with_control_in_korean_is_the_control_byte_of_its_latin_letter() {
    let key = with(letter_key(8, ("ㅊ", "c")), CONTROL);
    assert_eq!(told_without_a_mode(&key), "\u{3}");
}

#[test]
fn control_and_option_in_dvorak_take_the_letter_that_the_key_gives_there() {
    let with_control = with(letter_key(CODE_OF_I, ("c", "c")), CONTROL);
    assert_eq!(told_without_a_mode(&with_control), "\u{3}");
    let with_option = with(letter_key(CODE_OF_N, ("b", "b")), OPTION);
    assert_eq!(told_without_a_mode(&with_option), "\u{1B}b");
}

#[test]
fn a_cursor_key_follows_mode_1() {
    let set = modes(&[Mode::CursorKeysInTheApplicationForm]);
    assert_eq!(told_without_a_mode(&named(UP)), "\u{1B}[A");
    assert_eq!(told(&named(UP), set), "\u{1B}OA");
}

#[test]
fn a_cursor_key_names_its_modifier() {
    assert_eq!(
        told_without_a_mode(&with(named(LEFT), SHIFT)),
        "\u{1B}[1;2D"
    );
    assert_eq!(
        told_without_a_mode(&with(named(LEFT), CONTROL)),
        "\u{1B}[1;5D"
    );
}

#[test]
fn a_key_of_the_keypad_follows_the_mode_of_the_keypad() {
    let set = modes(&[Mode::KeypadInTheApplicationForm]);
    let five = named(FIVE_OF_THE_KEYPAD);
    assert_eq!(told_without_a_mode(&five), "5");
    assert_eq!(told(&five, set), "\u{1B}Ou");
}

#[test]
fn shift_changes_tab_and_leaves_enter() {
    assert_eq!(told_without_a_mode(&with(named(TAB), SHIFT)), "\u{1B}[Z");
    assert_eq!(told_without_a_mode(&with(named(ENTER), SHIFT)), "\r");
}

#[test]
fn backspace_is_the_byte_7f() {
    assert_eq!(told_without_a_mode(&named(BACKSPACE)), "\u{7F}");
}

#[test]
fn a_release_without_a_keyboard_mode_is_nothing() {
    assert_eq!(told_without_a_mode(&released(letter("a"))), "");
}

#[test]
fn option_is_alt_in_latin_and_in_korean_and_with_return() {
    assert_eq!(told_without_a_mode(&with(letter("b"), OPTION)), "\u{1B}b");
    let korean = with(letter_key(11, ("ㅠ", "b")), OPTION);
    assert_eq!(told_without_a_mode(&korean), "\u{1B}b");
    assert_eq!(told_without_a_mode(&with(named(ENTER), OPTION)), "\u{1B}\r");
}

#[test]
fn option_that_types_gives_the_character_and_an_arrow_keeps_alt() {
    let typed = Key {
        text: "©".to_owned(),
        ..with(letter("g"), OPTION)
    };
    assert_eq!(told_where_option_types(&typed), "©");
    assert_eq!(
        told_where_option_types(&with(named(LEFT), OPTION)),
        "\u{1B}[1;3D"
    );
}

#[test]
fn a_letter_with_option_that_comes_without_a_character_keeps_alt_where_option_types() {
    let without_a_character = with(letter("b"), OPTION);
    assert_eq!(told_where_option_types(&without_a_character), "\u{1B}b");
}

#[test]
fn flag_1_tells_enter_with_shift_apart_from_enter() {
    let with_shift = with(named(ENTER), SHIFT);
    assert_eq!(told_with_flags(1, &with_shift), "\u{1B}[13;2u");
    assert_eq!(told_with_flags(1, &named(ENTER)), "\r");
}

#[test]
fn flag_1_tells_control_in_korean_with_the_latin_letter() {
    let key = with(letter_key(8, ("ㅊ", "c")), CONTROL);
    assert_eq!(told_with_flags(1, &key), "\u{1B}[99;5u");
}

#[test]
fn flag_2_tells_repeats_and_releases_but_no_release_of_enter() {
    let escape = named(ESCAPE);
    assert_eq!(told_with_flags(3, &escape), "\u{1B}[27u");
    assert_eq!(
        told_with_flags(3, &repeated(escape.clone())),
        "\u{1B}[27;1:2u"
    );
    assert_eq!(told_with_flags(3, &released(escape)), "\u{1B}[27;1:3u");
    assert_eq!(told_with_flags(3, &named(ENTER)), "\r");
    assert_eq!(told_with_flags(3, &released(named(ENTER))), "");
}

#[test]
fn flag_4_adds_the_shifted_letter_and_that_of_the_us_layout() {
    let shifted = with(letter("a"), &[Modifier::Control, Modifier::Shift]);
    assert_eq!(told_with_flags(5, &shifted), "\u{1B}[97:65;6u");
    let of_dvorak = with(letter_key(CODE_OF_I, ("c", "c")), CONTROL);
    assert_eq!(told_with_flags(5, &of_dvorak), "\u{1B}[99::105;5u");
}

#[test]
fn flag_8_tells_each_key_in_a_sequence() {
    let keys = [
        (ENTER, "\u{1B}[13u"),
        (TAB, "\u{1B}[9u"),
        (BACKSPACE, "\u{1B}[127u"),
    ];
    for (code, expected) in keys {
        assert_eq!(told_with_flags(8, &named(code)), expected);
    }
    assert_eq!(told_with_flags(8, &letter("1")), "\u{1B}[49u");
}

#[test]
fn flag_8_tells_a_modifier_alone() {
    let key = ModifierKey {
        code: LEFT_SHIFT,
        modifiers_after_it: Modifiers::of(SHIFT),
    };
    let modes = Modes {
        keyboard_flags: 8,
        ..no_modes()
    };
    let bytes = bytes_of_a_modifier((key, KeyPhase::Press), modes);
    assert_eq!(bytes, b"\x1B[57441;2u");
    assert_eq!(bytes_of_a_modifier((key, KeyPhase::Press), no_modes()), b"");
}

#[test]
fn flags_8_and_16_add_the_text() {
    assert_eq!(told_with_flags(24, &letter("a")), "\u{1B}[97;;97u");
}

#[test]
fn level_2_tells_a_key_without_a_form_of_its_own_with_its_modifier() {
    let cases = [
        (with(named(ENTER), SHIFT), "\u{1B}[27;2;13~"),
        (named(TAB), "\t"),
        (control("i"), "\u{1B}[27;5;105~"),
        (control("c"), "\u{1B}[27;5;99~"),
        (with(named(UP), SHIFT), "\u{1B}[1;2A"),
        (with(letter("b"), OPTION), "\u{1B}[27;3;98~"),
        (with(named(ENTER), OPTION), "\u{1B}[27;3;13~"),
        (with(named(BACKSPACE), OPTION), "\u{1B}[27;3;127~"),
        (with(letter("1"), OPTION), "\u{1B}[27;3;49~"),
        (
            with(letter_key(CODE_OF_THE_SLASH, ("/", "/")), OPTION),
            "\u{1B}[27;3;47~",
        ),
        (
            with(letter_key(CODE_OF_THE_BRACKET, ("[", "[")), CONTROL),
            "\u{1B}[27;5;91~",
        ),
        (control(" "), "\u{1B}[27;5;32~"),
    ];
    for (key, expected) in cases {
        assert_eq!(told_at_level_2(&key), expected);
    }
}

#[test]
fn a_program_that_goes_back_from_level_2_gets_the_plain_forms_again() {
    let mut world = World::of(tabs(1));
    let at_level_2 = Modes {
        level_of_modify_other_keys: 2,
        ..no_modes()
    };
    for (modes, sent) in [
        (at_level_2, "\u{1B}[27;2;13~\u{1B}[27;5;105~"),
        (no_modes(), "\r\t"),
    ] {
        world.use_modes(10, modes);
        world.forget();
        world.press_and_let_go(with(named(ENTER), SHIFT));
        world.press_and_let_go(control("i"));
        assert_eq!(world.typed(10), sent);
    }
}

#[test]
fn caps_lock_is_a_modifier_with_a_kitty_flag_and_none_at_level_2() {
    let shift_enter = with(named(ENTER), &[Modifier::Shift, Modifier::CapsLock]);
    let cases = [
        (with(named(ENTER), CAPS_LOCK), "\r"),
        (shift_enter.clone(), "\u{1B}[27;2;13~"),
        (with(named(UP), CAPS_LOCK), "\u{1B}[A"),
    ];
    for (key, expected) in cases {
        assert_eq!(told_at_level_2(&key), expected);
    }
    assert_eq!(told_with_flags(1, &shift_enter), "\u{1B}[13;66u");
}

#[test]
fn a_kitty_flag_goes_before_level_2() {
    let modes = Modes {
        keyboard_flags: 1,
        level_of_modify_other_keys: 2,
        ..no_modes()
    };
    assert_eq!(told(&with(named(ENTER), SHIFT), modes), "\u{1B}[13;2u");
}

#[test]
fn a_confirmed_text_is_utf_8_but_with_the_flags_8_and_16() {
    let text_with = |keyboard_flags, level_of_modify_other_keys| {
        let modes = Modes {
            keyboard_flags,
            level_of_modify_other_keys,
            ..no_modes()
        };
        String::from_utf8(bytes_of_a_text("한", modes)).unwrap()
    };
    for (flags, level) in [(0, 0), (1, 0), (3, 0), (8, 0), (0, 2)] {
        assert_eq!(text_with(flags, level), "한");
    }
    assert_eq!(text_with(24, 0), "\u{1B}[0;;54620u");
}

#[test]
fn an_inserted_text_loses_its_control_characters() {
    let text = "가\u{10}나\u{1B}다\n라\u{7F}마\u{9B}바";
    assert_eq!(bytes_of_a_text(text, no_modes()), "가나다라마바".as_bytes());
}
