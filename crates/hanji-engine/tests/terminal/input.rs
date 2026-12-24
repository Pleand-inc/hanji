#![cfg(test)]

use hanji_engine::terminal::{
    CursorLook, CursorShape, InputModes, KeyForm, ModifyOtherKeys, MouseForm, MouseReports,
    ScreenInUse,
};

use crate::reading::{after, cursor_of};

fn modes_after(text: &str) -> InputModes {
    after((80, 24), text).input_modes()
}

fn look_after(text: &str) -> CursorLook {
    after((80, 24), text).cursor_look()
}

fn flags_after(text: &str) -> u8 {
    after((80, 24), text).keyboard_flags()
}

fn flags_after_each(sequences: &[&str]) -> Vec<u8> {
    (1..=sequences.len())
        .map(|count| flags_after(&sequences[..count].concat()))
        .collect()
}

fn flags_put_from_1_to_9() -> String {
    (1..=9)
        .map(|flags| format!("\x1B[>{flags}u"))
        .collect::<Vec<_>>()
        .concat()
}

#[test]
fn a_new_terminal_has_the_modes_of_the_table() {
    assert_eq!(
        modes_after(""),
        InputModes {
            cursor_keys: KeyForm::Usual,
            keypad: KeyForm::Usual,
            mouse: MouseReports::None,
            mouse_form: MouseForm::Usual,
            wheel_sends_cursor_keys: true,
            focus_is_reported: false,
            paste_is_marked: false,
            modify_other_keys: ModifyOtherKeys::Level0,
        }
    );
    assert_eq!(
        look_after(""),
        CursorLook {
            is_shown: true,
            shape: CursorShape::DefaultOfTheViewer,
            blinks: false,
        }
    );
}

#[test]
fn each_mode_of_input_is_changed_alone_and_changed_back() {
    let new = InputModes::default();
    let application_cursor_keys = InputModes {
        cursor_keys: KeyForm::Application,
        ..new
    };
    let application_keypad = InputModes {
        keypad: KeyForm::Application,
        ..new
    };
    let mouse = |mouse: MouseReports| InputModes { mouse, ..new };
    for (change, changed, back) in [
        ("\x1B[?1h", application_cursor_keys, "\x1B[?1l"),
        ("\x1B=", application_keypad, "\x1B>"),
        ("\x1B[?66h", application_keypad, "\x1B[?66l"),
        ("\x1B[?1000h", mouse(MouseReports::Presses), "\x1B[?1000l"),
        (
            "\x1B[?1002h",
            mouse(MouseReports::PressesAndDrags),
            "\x1B[?1002l",
        ),
        ("\x1B[?1003h", mouse(MouseReports::AllMotion), "\x1B[?1003l"),
        (
            "\x1B[?1006h",
            InputModes {
                mouse_form: MouseForm::Sgr,
                ..new
            },
            "\x1B[?1006l",
        ),
        (
            "\x1B[?1007l",
            InputModes {
                wheel_sends_cursor_keys: false,
                ..new
            },
            "\x1B[?1007h",
        ),
        (
            "\x1B[?1004h",
            InputModes {
                focus_is_reported: true,
                ..new
            },
            "\x1B[?1004l",
        ),
        (
            "\x1B[?2004h",
            InputModes {
                paste_is_marked: true,
                ..new
            },
            "\x1B[?2004l",
        ),
        (
            "\x1B[>4;2m",
            InputModes {
                modify_other_keys: ModifyOtherKeys::Level2,
                ..new
            },
            "\x1B[>4m",
        ),
    ] {
        assert_eq!(modes_after(change), changed, "{change:?}");
        assert_eq!(modes_after(&format!("{change}{back}")), new, "{back:?}");
    }
}

#[test]
fn the_cursor_is_hidden_and_shown_and_blinks_and_stands_still() {
    let new = CursorLook::default();
    let hidden = CursorLook {
        is_shown: false,
        ..new
    };
    assert_eq!(look_after("\x1B[?25l"), hidden);
    assert_eq!(look_after("\x1B[?25l\x1B[?25h"), new);
    let blinking = CursorLook {
        blinks: true,
        ..new
    };
    assert_eq!(look_after("\x1B[?12h"), blinking);
    assert_eq!(look_after("\x1B[?12h\x1B[?12l"), new);
}

#[test]
fn each_shape_of_the_cursor_is_set_with_its_blinking() {
    for (number, shape, blinks) in [
        (1, CursorShape::Block, true),
        (2, CursorShape::Block, false),
        (3, CursorShape::Underline, true),
        (4, CursorShape::Underline, false),
        (5, CursorShape::Bar, true),
        (6, CursorShape::Bar, false),
    ] {
        let set = format!("\x1B[?25l\x1B[{number} q");
        let look = CursorLook {
            is_shown: false,
            shape,
            blinks,
        };
        assert_eq!(look_after(&set), look, "{number}");
        assert_eq!(look_after(&format!("{set}\x1B[7 q")), look, "{number}");
        let back = look_after(&format!("{set}\x1B[ q\x1B[?25h"));
        assert_eq!(back, CursorLook::default(), "{number}");
    }
}

#[test]
fn one_kind_of_mouse_report_replaces_another() {
    let two = "\x1B[?1003h\x1B[?1000h";
    assert_eq!(modes_after(two).mouse, MouseReports::Presses);
    assert_eq!(
        modes_after(&format!("{two}\x1B[?1000l")).mouse,
        MouseReports::None
    );
}

#[test]
fn a_program_takes_back_another_kind_of_mouse_report_than_it_set() {
    for back in ["\x1B[?1000l", "\x1B[?1002l"] {
        let modes = modes_after(&format!("\x1B[?1003h{back}"));
        assert_eq!(modes.mouse, MouseReports::None, "{back:?}");
    }
}

#[test]
fn the_mouse_is_set_and_taken_back_in_one_sequence() {
    let set = "\x1B[?1000;9999;1006h";
    let modes = modes_after(set);
    assert_eq!(modes.mouse, MouseReports::Presses);
    assert_eq!(modes.mouse_form, MouseForm::Sgr);
    let back = modes_after(&format!("{set}\x1B[?1000;1006l"));
    assert_eq!(back, InputModes::default());
}

#[test]
fn setting_the_modes_gives_the_program_no_byte() {
    let every_mode = "\x1B[?1;66;1000;1002;1003;1006;1007;1004;2004;25;12h\x1B=\x1B[>4;2m\x1B[5 q";
    let mut terminal = after((80, 24), every_mode);
    assert_eq!(terminal.take_the_replies(), b"");
    assert!(terminal.input_modes().paste_is_marked);
}

#[test]
fn a_level_of_modify_other_keys_that_is_not_kept_is_level_0() {
    let level_2 = "\x1B[>4;2m";
    assert_eq!(
        modes_after(level_2).modify_other_keys,
        ModifyOtherKeys::Level2
    );
    for other in ["\x1B[>4;1m", "\x1B[>4;3m", "\x1B[>4m"] {
        let modes = modes_after(&format!("{level_2}{other}"));
        assert_eq!(
            modes.modify_other_keys,
            ModifyOtherKeys::Level0,
            "{other:?}"
        );
    }
    let of_another_resource = modes_after(&format!("{level_2}\x1B[>1;0m"));
    assert_eq!(
        of_another_resource.modify_other_keys,
        ModifyOtherKeys::Level2
    );
}

#[test]
fn keyboard_flags_are_put_changed_and_taken_off() {
    let sequences = [
        "\x1B[>1u",
        "\x1B[=2;2u",
        "\x1B[=1;3u",
        "\x1B[=8;1u",
        "\x1B[<u",
    ];
    assert_eq!(flags_after_each(&sequences), [1, 3, 2, 8, 0]);
}

#[test]
fn keyboard_flags_are_replaced_without_a_way_and_left_by_an_unknown_one() {
    assert_eq!(
        flags_after_each(&["\x1B[>3u", "\x1B[=4u", "\x1B[=1;4u"]),
        [3, 4, 4]
    );
    assert_eq!(flags_after("\x1B[=5u"), 5);
}

#[test]
fn keyboard_flags_that_are_changed_on_an_empty_stack_make_an_entry() {
    assert_eq!(flags_after_each(&["\x1B[=5;1u", "\x1B[<u"]), [5, 0]);
}

#[test]
fn keyboard_flags_above_31_have_no_effect() {
    assert_eq!(
        flags_after_each(&["\x1B[>31u", "\x1B[>32u", "\x1B[=32u", "\x1B[<u"]),
        [31, 31, 31, 0]
    );
}

#[test]
fn each_screen_has_its_own_keyboard_flags() {
    assert_eq!(
        flags_after_each(&["\x1B[>1u", "\x1B[?1049h", "\x1B[>15u", "\x1B[?1049l"]),
        [1, 0, 15, 1]
    );
}

#[test]
fn taking_off_more_keyboard_flags_than_there_are_leaves_none() {
    let nine = flags_put_from_1_to_9();
    assert_eq!(flags_after(&format!("{nine}\x1B[<8u")), 0);
    assert_eq!(flags_after(&format!("{nine}\x1B[<8u\x1B[<5u")), 0);
}

#[test]
fn a_ninth_entry_of_keyboard_flags_drops_the_oldest() {
    let nine = flags_put_from_1_to_9();
    assert_eq!(flags_after(&nine), 9);
    assert_eq!(flags_after(&format!("{nine}\x1B[<7u")), 2);
}

#[test]
fn the_alternate_screen_begins_without_keyboard_flags_each_time() {
    for mode in ["47", "1047", "1049"] {
        let first = format!("\x1B[?{mode}h\x1B[>15u\x1B[?{mode}l");
        assert_eq!(flags_after(&format!("{first}\x1B[?{mode}h")), 0, "{mode}");
    }
}

#[test]
fn a_soft_reset_sets_the_keys_and_the_cursor_back_and_leaves_the_other_modes() {
    let set_back = "\x1B[?1;66h\x1B[>4;2m\x1B[?25l\x1B[5 q";
    let left = "\x1B[>1u\x1B[?1003;1006;1004;2004h\x1B[?1007l\x1B[20;5H";
    let terminal = after((80, 24), &format!("{set_back}{left}\x1B[!p"));
    assert_eq!(terminal.input_modes(), modes_after(left));
    assert_ne!(terminal.input_modes(), InputModes::default());
    assert_eq!(terminal.cursor_look(), CursorLook::default());
    assert_eq!(terminal.keyboard_flags(), 1);
    assert_eq!(cursor_of(&terminal), (20, 5));
}

#[test]
fn a_full_reset_sets_the_modes_and_the_keyboard_flags_of_both_screens_back() {
    let modes = "\x1B[?1;66;1003;1006;1004;2004h\x1B[?1007;25l\x1B[>4;2m\x1B[5 q";
    let terminal = after((80, 24), &format!("{modes}\x1B[>1u\x1B[?47h\x1B[>2u\x1Bc"));
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Main);
    assert_eq!(terminal.input_modes(), InputModes::default());
    assert_eq!(terminal.cursor_look(), CursorLook::default());
    assert_eq!(terminal.keyboard_flags(), 0);
}
