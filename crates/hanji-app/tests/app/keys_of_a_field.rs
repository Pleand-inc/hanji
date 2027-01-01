#![cfg(test)]

use hanji_app::text_field::{DoesInAField, Edit, TextField};
use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifier, Modifiers};

const BACKSPACE: u16 = 0x33;
const DELETE: u16 = 0x75;
const LEFT: u16 = 0x7B;
const RIGHT: u16 = 0x7C;
const HOME: u16 = 0x73;
const END: u16 = 0x77;
const INSERT: u16 = 0x72;
const ALONE: &[Modifier] = &[];
const SHIFT: &[Modifier] = &[Modifier::Shift];
const OPT: &[Modifier] = &[Modifier::Option];
const OPT_AND_SHIFT: &[Modifier] = &[Modifier::Option, Modifier::Shift];
const CMD: &[Modifier] = &[Modifier::Command];
const CMD_AND_SHIFT: &[Modifier] = &[Modifier::Command, Modifier::Shift];
const CONTROL: &[Modifier] = &[Modifier::Control];
const CONTROL_AND_SHIFT_ON_WINDOWS: &[Modifier] = CMD;
const LETTERS_OF_THE_TABLE: [&str; 5] = ["a", "c", "x", "v", "z"];

type Pressed = (u16, &'static [Modifier]);
type Reading = fn(&Key) -> Option<DoesInAField>;

fn key((code, letter): (u16, &str), held: &[Modifier]) -> Key {
    Key {
        phase: KeyPhase::Press,
        code,
        modifiers: Modifiers::of(held),
        text: String::new(),
        letters: Letters {
            given: letter.to_owned(),
            without_modifiers: letter.to_owned(),
            with_shift: letter.to_uppercase(),
            with_command: letter.to_owned(),
        },
    }
}

fn letter(letter: &str, held: &[Modifier]) -> Key {
    key((0, letter), held)
}

fn field_with(text: &str) -> TextField {
    let mut field = TextField::for_a_command_or_an_expression();
    field.paste(text);
    field
}

fn edit(field: &mut TextField, reading: Reading, key: &Key) {
    if let Some(DoesInAField::Edits(edit)) = reading(key) {
        field.edit(edit);
    }
}

fn press(field: &mut TextField, (code, held): Pressed) {
    edit(field, DoesInAField::on_macos, &key((code, ""), held));
}

fn press_on_windows(field: &mut TextField, (code, held): Pressed) {
    edit(field, DoesInAField::on_windows, &key((code, ""), held));
}

fn press_cmd_and(field: &mut TextField, text: &str) {
    edit(field, DoesInAField::on_macos, &letter(text, CMD));
}

fn does_again(field: &mut TextField) {
    edit(field, DoesInAField::on_macos, &letter("z", CMD_AND_SHIFT));
}

fn shown(field: &TextField) -> String {
    let parts = field.parts();
    format!("{}[{}]{}", parts.before, parts.selected, parts.after)
}

fn after_each(text: &str, keys: &[Pressed]) -> Vec<String> {
    let mut field = field_with(text);
    let after = |pressed: &Pressed| {
        press(&mut field, *pressed);
        shown(&field)
    };
    keys.iter().map(after).collect()
}

fn after_each_on_windows(text: &str, keys: &[Pressed]) -> Vec<String> {
    let mut field = field_with(text);
    let after = |pressed: &Pressed| {
        press_on_windows(&mut field, *pressed);
        shown(&field)
    };
    keys.iter().map(after).collect()
}

#[test]
fn the_cursor_goes_and_deletes_by_a_character() {
    let keys = [
        (LEFT, ALONE),
        (BACKSPACE, ALONE),
        (LEFT, ALONE),
        (RIGHT, ALONE),
        (LEFT, SHIFT),
        (DELETE, ALONE),
        (DELETE, ALONE),
    ];
    assert_eq!(
        after_each("한글ab", &keys),
        [
            "한글a[]b",
            "한글[]b",
            "한[]글b",
            "한글[]b",
            "한[글]b",
            "한[]b",
            "한[]"
        ]
    );
}

#[test]
fn opt_goes_and_deletes_by_a_word_and_cmd_to_a_side() {
    let back = [
        (LEFT, OPT),
        (LEFT, OPT_AND_SHIFT),
        (BACKSPACE, ALONE),
        (BACKSPACE, CMD),
    ];
    assert_eq!(
        after_each("fix the login", &back),
        [
            "fix the []login",
            "fix [the ]login",
            "fix []login",
            "[]login"
        ]
    );
    let on = [
        (LEFT, CMD),
        (RIGHT, OPT),
        (DELETE, OPT),
        (RIGHT, CMD),
        (LEFT, CMD),
        (DELETE, CMD),
    ];
    assert_eq!(
        after_each("fix the login", &on),
        [
            "[]fix the login",
            "fix[] the login",
            "fix[] login",
            "fix login[]",
            "[]fix login",
            "[]"
        ]
    );
}

#[test]
fn a_selection_grows_and_shrinks_at_the_end_with_the_cursor() {
    let keys = [
        (HOME, ALONE),
        (RIGHT, ALONE),
        (RIGHT, ALONE),
        (RIGHT, SHIFT),
        (RIGHT, SHIFT),
        (LEFT, SHIFT),
        (HOME, SHIFT),
    ];
    assert_eq!(
        after_each("login", &keys)[3..],
        ["lo[g]in", "lo[gi]n", "lo[g]in", "[lo]gin"]
    );
}

#[test]
fn a_selection_of_everything_has_its_cursor_at_the_end() {
    let mut field = field_with("login");
    press_cmd_and(&mut field, "a");
    press(&mut field, (LEFT, SHIFT));
    assert_eq!(shown(&field), "[logi]n");
}

#[test]
fn a_selected_part_is_deleted_whole_by_each_key_that_deletes() {
    for last in [
        (BACKSPACE, OPT),
        (BACKSPACE, CMD),
        (DELETE, OPT),
        (DELETE, CMD),
    ] {
        let keys = [
            (HOME, ALONE),
            (RIGHT, OPT),
            (RIGHT, ALONE),
            (RIGHT, SHIFT),
            (RIGHT, SHIFT),
            last,
        ];
        let after = after_each("fix the login", &keys);
        assert_eq!(after[4..], ["fix [th]e login", "fix []e login"]);
    }
}

#[test]
fn shift_selects_to_each_side_and_by_a_word() {
    for (last, selected) in [
        ((RIGHT, CMD_AND_SHIFT), "fix[ login]"),
        ((END, SHIFT), "fix[ login]"),
        ((RIGHT, OPT_AND_SHIFT), "fix[ login]"),
        ((LEFT, CMD_AND_SHIFT), "[fix] login"),
        ((HOME, SHIFT), "[fix] login"),
    ] {
        let keys = [(HOME, ALONE), (RIGHT, OPT), last];
        assert_eq!(after_each("fix login", &keys)[2], selected, "{last:?}");
    }
}

#[test]
fn home_and_end_go_to_the_sides() {
    let keys = [(HOME, ALONE), (END, ALONE)];
    assert_eq!(after_each("login", &keys), ["[]login", "login[]"]);
}

#[test]
fn a_move_without_shift_leaves_nothing_selected() {
    for (pressed, place) in [
        ((LEFT, ALONE), "[]fix login"),
        ((RIGHT, ALONE), "fix login[]"),
        ((HOME, ALONE), "[]fix login"),
        ((END, ALONE), "fix login[]"),
        ((LEFT, OPT), "fix []login"),
    ] {
        let mut field = field_with("fix login");
        press_cmd_and(&mut field, "a");
        press(&mut field, pressed);
        assert_eq!(shown(&field), place, "{pressed:?}");
    }
}

#[test]
fn a_word_ends_at_a_slash_and_not_at_a_full_stop_between_letters() {
    let keys = [(BACKSPACE, OPT), (BACKSPACE, OPT)];
    assert_eq!(after_each("src/main.rs", &keys), ["src/[]", "[]"]);
}

#[test]
fn letters_together_are_one_change_and_deletions_together_another() {
    let mut field = field_with("fix the login");
    for _ in 0..3 {
        press(&mut field, (BACKSPACE, ALONE));
    }
    field.insert("o");
    field.insert("g");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "fix the lo[]");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "fix the login[]");
}

#[test]
fn a_move_parts_the_letters_before_it_from_those_behind_it() {
    let mut field = field_with("");
    field.insert("a");
    field.insert("b");
    press(&mut field, (LEFT, ALONE));
    field.insert("c");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "a[]b");
    field.insert("d");
    assert_eq!(shown(&field), "ad[]b");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "a[]b");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "[]");
}

#[test]
fn a_move_parts_the_deletions_before_it_from_those_behind_it() {
    let mut field = field_with("login");
    for pressed in [(BACKSPACE, ALONE), (HOME, ALONE), (DELETE, ALONE)] {
        press(&mut field, pressed);
    }
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "[]logi");
}

#[test]
fn a_selection_parts_the_changes_and_comes_back_with_the_text() {
    for selects in [
        |field: &mut TextField| press_cmd_and(field, "a"),
        |field: &mut TextField| press(field, (HOME, SHIFT)),
    ] {
        let mut field = field_with("");
        field.insert("ab");
        selects(&mut field);
        field.insert("c");
        press(&mut field, (HOME, ALONE));
        press(&mut field, (DELETE, ALONE));
        for shown_then in ["[]c", "[ab]", "[]"] {
            press_cmd_and(&mut field, "z");
            assert_eq!(shown(&field), shown_then);
        }
    }
}

#[test]
fn a_selection_parts_the_deletions_before_it_from_those_behind_it() {
    let mut field = field_with("login");
    for pressed in [(BACKSPACE, ALONE), (HOME, SHIFT), (DELETE, ALONE)] {
        press(&mut field, pressed);
    }
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "[logi]");
}

#[test]
fn what_is_typed_after_a_change_was_taken_back_is_a_change_of_its_own() {
    let mut field = field_with("");
    field.insert("ab");
    press(&mut field, (BACKSPACE, ALONE));
    press_cmd_and(&mut field, "z");
    field.insert("c");
    assert_eq!(shown(&field), "abc[]");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "ab[]");
}

#[test]
fn words_that_are_deleted_one_after_another_are_one_change() {
    let mut field = field_with("fix the login");
    for _ in 0..2 {
        press(&mut field, (BACKSPACE, OPT));
    }
    assert_eq!(shown(&field), "fix []");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "fix the login[]");
}

#[test]
fn a_cut_and_a_paste_are_a_change_each() {
    let mut field = field_with("login");
    press_cmd_and(&mut field, "a");
    assert_eq!(field.cut(), "login");
    field.paste("login");
    field.paste("login");
    for shown_then in ["login[]", "[]", "[login]"] {
        press_cmd_and(&mut field, "z");
        assert_eq!(shown(&field), shown_then);
    }
}

#[test]
fn nothing_is_taken_back_where_no_change_is_left() {
    let mut field = field_with("");
    field.insert("a");
    for _ in 0..2 {
        press_cmd_and(&mut field, "z");
        assert_eq!(shown(&field), "[]");
    }
    assert_eq!(field.cut(), "");
    field.insert("b");
    assert_eq!(shown(&field), "b[]");
}

#[test]
fn what_was_taken_back_is_done_again_step_by_step() {
    let mut field = field_with("login");
    press(&mut field, (BACKSPACE, ALONE));
    press_cmd_and(&mut field, "a");
    field.insert("ab");
    for _ in 0..2 {
        press_cmd_and(&mut field, "z");
    }
    assert_eq!(shown(&field), "login[]");
    for shown_then in ["[logi]", "ab[]", "ab[]"] {
        does_again(&mut field);
        assert_eq!(shown(&field), shown_then);
    }
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "[logi]");
}

#[test]
fn a_new_change_leaves_nothing_to_do_again() {
    let mut field = field_with("login");
    press(&mut field, (BACKSPACE, ALONE));
    press_cmd_and(&mut field, "z");
    field.insert("s");
    does_again(&mut field);
    assert_eq!(shown(&field), "logins[]");
}

#[test]
fn a_move_leaves_what_was_taken_back_to_be_done_again() {
    let mut field = field_with("login");
    press(&mut field, (BACKSPACE, ALONE));
    press_cmd_and(&mut field, "z");
    press(&mut field, (HOME, ALONE));
    press(&mut field, (RIGHT, SHIFT));
    does_again(&mut field);
    assert_eq!(shown(&field), "logi[]");
}

#[test]
fn what_is_typed_after_a_change_was_done_again_is_a_change_of_its_own() {
    let mut field = field_with("");
    field.insert("a");
    press_cmd_and(&mut field, "z");
    does_again(&mut field);
    field.insert("b");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "a[]");
}

#[test]
fn what_is_deleted_after_a_change_was_done_again_is_a_change_of_its_own() {
    let mut field = field_with("login");
    press(&mut field, (BACKSPACE, ALONE));
    press_cmd_and(&mut field, "z");
    does_again(&mut field);
    press(&mut field, (BACKSPACE, ALONE));
    assert_eq!(shown(&field), "log[]");
    press_cmd_and(&mut field, "z");
    assert_eq!(shown(&field), "logi[]");
}

#[test]
fn the_keys_that_do_again_are_those_of_each_system() {
    let does_again = Some(DoesInAField::Edits(Edit::DoesAgain));
    let keys: [(Reading, &str, &[Modifier]); 3] = [
        (DoesInAField::on_macos, "z", CMD_AND_SHIFT),
        (DoesInAField::on_windows, "y", CONTROL),
        (DoesInAField::on_windows, "z", CONTROL_AND_SHIFT_ON_WINDOWS),
    ];
    for (reading, text, held) in keys {
        assert_eq!(reading(&letter(text, held)), does_again, "{text} {held:?}");
    }
    assert_eq!(DoesInAField::on_macos(&letter("y", CMD)), None);
}

#[test]
fn the_last_fifty_changes_are_taken_back() {
    let mut field = field_with("");
    for _ in 0..51 {
        field.paste("a");
    }
    for _ in 0..51 {
        press_cmd_and(&mut field, "z");
    }
    assert_eq!(shown(&field), "a[]");
}

#[test]
fn control_with_a_letter_of_the_table_does_what_cmd_does_with_it() {
    for text in LETTERS_OF_THE_TABLE {
        let of_cmd = DoesInAField::on_macos(&letter(text, CMD));
        assert_ne!(of_cmd, None, "{text}");
        let on_windows = DoesInAField::on_windows(&letter(text, CONTROL));
        assert_eq!(on_windows, of_cmd, "{text}");
    }
}

#[test]
fn control_and_shift_with_a_letter_are_cmd_with_it() {
    for text in ["a", "c", "x", "v"] {
        let pressed = letter(text, CONTROL_AND_SHIFT_ON_WINDOWS);
        assert_eq!(
            DoesInAField::on_windows(&pressed),
            DoesInAField::on_macos(&pressed),
            "{text}"
        );
    }
}

#[test]
fn control_with_an_arrow_goes_to_the_start_of_a_word_or_behind_the_last() {
    let keys = [
        (HOME, CONTROL),
        (RIGHT, CONTROL),
        (RIGHT, CONTROL),
        (RIGHT, CONTROL),
        (LEFT, CONTROL),
        (END, CONTROL),
    ];
    assert_eq!(
        after_each_on_windows("fix  the login", &keys),
        [
            "[]fix  the login",
            "fix  []the login",
            "fix  the []login",
            "fix  the login[]",
            "fix  the []login",
            "fix  the login[]"
        ]
    );
}

#[test]
fn control_with_backspace_and_delete_take_out_what_its_arrows_pass() {
    let keys = [
        (LEFT, CONTROL),
        (BACKSPACE, CONTROL),
        (HOME, CONTROL),
        (DELETE, CONTROL),
    ];
    assert_eq!(
        after_each_on_windows("fix the login", &keys)[1..],
        ["fix []login", "[]fix login", "[]login"]
    );
}

#[test]
fn control_with_backspace_and_delete_take_out_a_selected_part_alone() {
    for last in [(BACKSPACE, CONTROL), (DELETE, CONTROL)] {
        let keys = [
            (HOME, ALONE),
            (RIGHT, CONTROL),
            (RIGHT, SHIFT),
            (RIGHT, SHIFT),
            (RIGHT, SHIFT),
            last,
        ];
        let after = after_each_on_windows("fix the login", &keys);
        assert_eq!(after[4..], ["fix [the] login", "fix [] login"]);
    }
}

#[test]
fn control_and_shift_select_what_control_passes() {
    for (pressed, selected) in [
        ((LEFT, CONTROL_AND_SHIFT_ON_WINDOWS), "fix [the ]login"),
        ((RIGHT, CONTROL_AND_SHIFT_ON_WINDOWS), "fix the [login]"),
        ((HOME, CONTROL_AND_SHIFT_ON_WINDOWS), "[fix the ]login"),
        ((END, CONTROL_AND_SHIFT_ON_WINDOWS), "fix the [login]"),
    ] {
        let after = after_each_on_windows("fix the login", &[(LEFT, CONTROL), pressed]);
        assert_eq!(after[1], selected, "{pressed:?}");
    }
}

#[test]
fn control_and_shift_with_backspace_and_delete_take_out_a_side() {
    for (pressed, left) in [(BACKSPACE, "[]login"), (DELETE, "fix the []")] {
        let keys = [(LEFT, CONTROL), (pressed, CONTROL_AND_SHIFT_ON_WINDOWS)];
        assert_eq!(after_each_on_windows("fix the login", &keys)[1], left);
    }
}

#[test]
fn a_move_with_control_leaves_nothing_selected() {
    for (pressed, place) in [
        ((LEFT, CONTROL), "fix []login"),
        ((RIGHT, CONTROL), "fix login[]"),
        ((HOME, CONTROL), "[]fix login"),
        ((END, CONTROL), "fix login[]"),
    ] {
        let mut field = field_with("fix login");
        press_cmd_and(&mut field, "a");
        press_on_windows(&mut field, pressed);
        assert_eq!(shown(&field), place, "{pressed:?}");
    }
}

#[test]
fn insert_copies_with_control_and_pastes_with_shift_also_under_caps_lock() {
    let with = |held: &[Modifier]| DoesInAField::on_windows(&key((INSERT, ""), held));
    assert_eq!(with(CONTROL), Some(DoesInAField::Copies));
    assert_eq!(with(SHIFT), Some(DoesInAField::Pastes));
    let under_caps_lock = [Modifier::CapsLock, Modifier::Control];
    assert_eq!(with(&under_caps_lock), Some(DoesInAField::Copies));
}

#[test]
fn insert_with_other_modifiers_does_nothing() {
    for held in [
        ALONE,
        CONTROL_AND_SHIFT_ON_WINDOWS,
        &[Modifier::Control, Modifier::Option],
    ] {
        let does = DoesInAField::on_windows(&key((INSERT, ""), held));
        assert_eq!(does, None, "{held:?}");
    }
}

#[test]
fn delete_with_shift_deletes_as_delete_does() {
    let keys = [(LEFT, CONTROL_AND_SHIFT_ON_WINDOWS), (DELETE, SHIFT)];
    assert_eq!(
        after_each_on_windows("fix the login", &keys)[1],
        "fix the []"
    );
}

#[test]
fn another_letter_with_control_is_no_key_of_a_field() {
    for text in ["w", "u", "k", "e"] {
        let does = DoesInAField::on_windows(&letter(text, CONTROL));
        assert_eq!(does, None, "{text}");
    }
}

#[test]
fn a_letter_that_altgr_writes_is_no_key_of_a_field() {
    for text in LETTERS_OF_THE_TABLE {
        let held = [Modifier::Control, Modifier::Option];
        assert_eq!(
            DoesInAField::on_windows(&letter(text, &held)),
            None,
            "{text}"
        );
    }
}

#[test]
fn on_macos_neither_control_nor_insert_does_anything_in_a_field() {
    for text in LETTERS_OF_THE_TABLE.into_iter().chain(["y"]) {
        let does = DoesInAField::on_macos(&letter(text, CONTROL));
        assert_eq!(does, None, "{text}");
    }
    for code in [LEFT, RIGHT, HOME, END, BACKSPACE, DELETE, INSERT] {
        let does = DoesInAField::on_macos(&key((code, ""), CONTROL));
        assert_eq!(does, None, "{code}");
    }
    assert_eq!(DoesInAField::on_macos(&key((INSERT, ""), SHIFT)), None);
}
