#![cfg(test)]

use hanji_configuration::pipe::told::Told;

use super::palette::{
    COUNT_OF_THE_DEFAULT_COMMANDS, LAST, NEW_TAB, NOTHING_IS_FOUND, every_command, is_open,
    opened_over, opened_with_the_init, paste, rows, text_of_the_field, write,
};
use crate::drawn::{labels, last_picture};
use crate::pressed_keys::{ENTER, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tabs};

const RENAME: &str = "탭 이름 바꾸기";
const TWO_TITLES: &str = "
(define-command 'split :title \"화면 나누기\" (lambda () #t))
(define-command 'read :title \"읽기\" (lambda () #t))";
const SETTINGS_IN_SIX_LETTERS: &str = "\u{1109}\u{1165}\u{11AF}\u{110C}\u{1165}\u{11BC}";

fn that_looks_for(text: &str) -> World {
    let mut world = opened_over(tabs(1));
    write(&mut world, text);
    world
}

#[test]
fn a_part_of_a_title_or_of_a_name_leaves_the_commands_that_hold_it() {
    let of_the_drawer = [
        "서랍 열고 닫기",
        "에이전트와 서랍 오가기",
        "탭이나 서랍 닫기",
    ];
    for (text, found) in [
        ("서랍", &of_the_drawer[..]),
        ("drawer", &of_the_drawer[..1]),
        ("DRAWER", &of_the_drawer[..1]),
        ("claude", &[LAST]),
    ] {
        assert_eq!(rows(&that_looks_for(text)), found, "{text}");
    }
}

#[test]
fn spaces_and_hyphens_do_not_count() {
    for text in ["새탭", "new tab", "newtab"] {
        assert!(rows(&that_looks_for(text)).contains(&NEW_TAB), "{text}");
    }
    let commands = every_command(&mut that_looks_for(" -"));
    assert_eq!(commands.len(), COUNT_OF_THE_DEFAULT_COMMANDS);
}

#[test]
fn each_letter_of_a_syllable_that_is_being_composed_finds_the_command() {
    let mut world = opened_over(tabs(1));
    for text in ["ㅇ", "이", "일"] {
        world.compose(text);
        assert!(rows(&world).contains(&RENAME), "{text}: {:?}", rows(&world));
    }

    world.tell_at_once(vec![
        Told::Text("이".to_owned()),
        Told::Composition("르".to_owned()),
    ]);

    assert_eq!(text_of_the_field(&world), "이르");
    assert_eq!(rows(&world), [RENAME]);
}

#[test]
fn a_double_vowel_and_a_double_final_consonant_are_found_by_their_first_key() {
    for (text, title) in [("호", "화면 나누기"), ("일", "읽기")] {
        let mut world = opened_with_the_init(tabs(1), TWO_TITLES);

        world.compose(text);

        assert!(rows(&world).contains(&title), "{text}: {:?}", rows(&world));
    }
}

#[test]
fn hangul_in_single_letters_finds_what_its_syllables_find() {
    let mut world = opened_over(tabs(1));

    paste(&mut world, SETTINGS_IN_SIX_LETTERS);

    assert_eq!(text_of_the_field(&world), SETTINGS_IN_SIX_LETTERS);
    assert_eq!(rows(&world), rows(&that_looks_for("설정")));
}

#[test]
fn a_text_that_no_command_holds_leaves_a_sentence() {
    let world = that_looks_for("zzz");

    assert_eq!(rows(&world), [""; 0]);
    let drawn = labels(last_picture(&world));
    assert!(drawn.iter().any(|(_, text)| *text == NOTHING_IS_FOUND));
}

#[test]
fn a_form_in_the_field_is_a_text_and_closes_no_tab() {
    let mut world = that_looks_for("(close-tab 1)");

    world.press_and_let_go(named(ENTER));

    assert_eq!(changes(&world), NO_CHANGE);
    assert!(is_open(&world));
    assert_eq!(text_of_the_field(&world), "(close-tab 1)");
}
