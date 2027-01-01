#![cfg(test)]

use hanji_configuration::pipe::told::{Clipboard, Key, Modifier};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Tab, TabChange};

use crate::elsewhere::world_with_others::WorldWithOthers;
use crate::finding::searched::find;
use crate::finding_commands::palette::press_the_key_of_the_palette;
use crate::holder_of_a_test::HolderOfATest;
use crate::names::field;
use crate::pressed_keys::{
    BACKSPACE, ENTER, LEFT, RIGHT, command, command_and_shift, control, letter, named, with,
};
use crate::settings::shown::started_with;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, cell, tab, tabs};

const DELETE: u16 = 0x75;
const HOME: u16 = 0x73;
const END: u16 = 0x77;
const INSERT: u16 = 0x72;
const EACH_KEY_BOUND: &str = r#"
(for-each (lambda (key) (bind-key key 'new-tab))
  (list "cmd+a" "cmd+c" "cmd+x" "cmd+v" "cmd+z" "cmd+shift+z"
        "opt+left" "opt+right" "opt+shift+right" "opt+backspace" "opt+delete"
        "cmd+left" "cmd+right" "cmd+backspace" "cmd+delete"))"#;

fn select_a_word(world: &mut World) {
    world.show(10, &["ls"]);
    world.click(2, (cell(1, 0), &[]));
    world.forget();
}

fn over_a_selected_word(forms: &str) -> World {
    let mut world = World::with(HolderOfATest::with(tabs(1)), forms);
    select_a_word(&mut world);
    world
}

fn that_names_a_tab(forms: &str) -> World {
    let mut world = over_a_selected_word(forms);
    world.press_and_let_go(command("r"));
    world
}

fn that_finds(forms: &str) -> World {
    let mut world = over_a_selected_word(forms);
    find(&mut world, "");
    world
}

fn with_the_palette(forms: &str) -> World {
    let mut world = started_with(tabs(1), &[("init.scm", forms)]);
    select_a_word(&mut world);
    press_the_key_of_the_palette(&mut world);
    world.forget();
    world
}

fn with_a_page_of_the_panel(forms: &str, button: &str) -> WorldWithOthers {
    let mut others = WorldWithOthers::with_the_forms(forms, &[]);
    select_a_word(&mut others.world);
    others.open_the_list();
    others.press(button);
    others.world.forget();
    others
}

pub fn in_each_field(forms: &str, does: impl Fn(&str, &mut World)) {
    does("the name of a tab", &mut that_names_a_tab(forms));
    does("the find bar", &mut that_finds(forms));
    does("the command palette", &mut with_the_palette(forms));
    for button in ["조직 만들기", "코드 입력"] {
        does(button, &mut with_a_page_of_the_panel(forms, button).world);
    }
}

pub fn shown(world: &World) -> String {
    let field = field(world).unwrap();
    format!("{}[{}]{}", field.before, field.selected, field.after)
}

pub fn write(world: &mut World, text: &str) {
    world.press_and_let_go(command("a"));
    world.press_and_let_go(named(BACKSPACE));
    world.confirm(text);
}

fn press(world: &mut World, key: Key) -> String {
    world.press_and_let_go(key);
    shown(world)
}

fn paste(world: &mut World, text: &str) -> String {
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text(text.to_owned()));
    shown(world)
}

#[test]
fn each_field_is_copied_pasted_over_cut_and_given_back() {
    in_each_field("", |name, world| {
        write(world, "1234");
        world.press_and_let_go(command("a"));
        world.press_and_let_go(command("c"));
        assert_eq!(world.copied(), ["1234"], "{name}");

        world.press_and_let_go(command("a"));
        assert_eq!(paste(world, "56\n78"), "56[]", "{name}");
        world.press_and_let_go(command("a"));
        assert_eq!(press(world, command("x")), "[]", "{name}");
        assert_eq!(world.copied(), ["1234", "56"], "{name}");
        assert_eq!(press(world, command("z")), "[56]", "{name}");
        assert_eq!(press(world, command("z")), "[1234]", "{name}");
        assert_eq!(press(world, command_and_shift("z")), "[56]", "{name}");
        assert_eq!(world.typed(10), "", "{name}");
    });
}

#[test]
fn what_is_selected_has_the_color_of_the_selection_in_each_field() {
    in_each_field("", |name, world| {
        write(world, "12");
        assert_eq!(press(world, command("a")), "[12]", "{name}");
        let selection = world.session.app.colors().unwrap().selection.opaque();
        let shown = field(world).unwrap();
        assert_eq!(shown.color_of_the_selection, selection, "{name}");
    });
}

#[test]
fn the_cursor_stands_at_the_end_of_the_selection_that_shift_moves_in_each_field() {
    let with_shift = |code| with(named(code), &[Modifier::Shift]);
    in_each_field("", |name, world| {
        write(world, "12");
        for (key, shown_then, is_before) in [
            (with_shift(LEFT), "1[2]", true),
            (with_shift(HOME), "[12]", true),
            (command("a"), "[12]", false),
            (with_shift(LEFT), "[1]2", false),
            (named(LEFT), "[]12", false),
        ] {
            assert_eq!(press(world, key), shown_then, "{name}");
            let shown = field(world).unwrap();
            assert_eq!(
                shown.has_the_cursor_before_the_selection, is_before,
                "{name}"
            );
        }
    });
}

#[test]
fn each_field_is_moved_through_and_deleted_in() {
    let with_opt = |code| with(named(code), &[Modifier::Option]);
    in_each_field("", |name, world| {
        write(world, "12 34");
        for (key, shown_then) in [
            (with_opt(LEFT), "12 []34"),
            (named(RIGHT), "12 3[]4"),
            (with(named(END), &[Modifier::Shift]), "12 3[4]"),
            (named(BACKSPACE), "12 3[]"),
            (named(HOME), "[]12 3"),
            (named(DELETE), "[]2 3"),
            (with(named(RIGHT), &[Modifier::Command]), "2 3[]"),
            (with_opt(BACKSPACE), "2 []"),
        ] {
            assert_eq!(press(world, key), shown_then, "{name}");
        }
        assert_eq!(world.typed(10), "", "{name}");
    });
}

#[test]
fn each_field_takes_its_keys_before_a_binding_of_the_configuration() {
    in_each_field(EACH_KEY_BOUND, |name, world| {
        write(world, "12 34");
        world.press_and_let_go(command("a"));
        world.press_and_let_go(command("c"));
        assert_eq!(world.copied(), ["12 34"], "{name}");
        for (key, shown_then) in [
            (command("x"), "[]"),
            (command("z"), "[12 34]"),
            (command_and_shift("z"), "[]"),
            (command("z"), "[12 34]"),
            (with(named(LEFT), &[Modifier::Option]), "12 []34"),
            (with(named(BACKSPACE), &[Modifier::Option]), "[]34"),
        ] {
            assert_eq!(press(world, key), shown_then, "{name}");
        }
        assert_eq!(paste(world, "5"), "5[]34", "{name}");
        assert_eq!(changes(world), NO_CHANGE, "{name}");
    });
}

#[test]
fn each_field_takes_the_other_moves_and_deletions_before_a_binding() {
    let with_opt = |code| with(named(code), &[Modifier::Option]);
    let with_cmd = |code| with(named(code), &[Modifier::Command]);
    let with_shift = |code| with(named(code), &[Modifier::Shift]);
    in_each_field(EACH_KEY_BOUND, |name, world| {
        write(world, "12 34 56");
        for (key, shown_then) in [
            (with_cmd(LEFT), "[]12 34 56"),
            (with_opt(RIGHT), "12[] 34 56"),
            (with_opt(DELETE), "12[] 56"),
            (
                with(named(RIGHT), &[Modifier::Option, Modifier::Shift]),
                "12[ 56]",
            ),
            (named(LEFT), "12[] 56"),
            (named(END), "12 56[]"),
            (with_shift(LEFT), "12 5[6]"),
            (with_shift(HOME), "[12 56]"),
            (named(RIGHT), "12 56[]"),
            (with_opt(LEFT), "12 []56"),
            (with_cmd(BACKSPACE), "[]56"),
            (with_cmd(DELETE), "[]"),
        ] {
            assert_eq!(press(world, key), shown_then, "{name}");
        }
        assert_eq!(changes(world), NO_CHANGE, "{name}");
        assert_eq!(world.typed(10), "", "{name}");
    });
}

#[test]
fn a_field_keeps_its_selected_part_where_nothing_is_pasted() {
    in_each_field("", |name, world| {
        write(world, "1234");
        world.press_and_let_go(command("a"));
        world.press_and_let_go(command("v"));
        world.give_the_clipboard(Clipboard::NeitherTextNorFiles);
        assert_eq!(shown(world), "[1234]", "{name}");
    });
}

#[test]
fn a_field_without_a_selected_part_copies_and_cuts_nothing() {
    in_each_field("", |name, world| {
        write(world, "1234");
        for letter in ["c", "x"] {
            assert_eq!(press(world, command(letter)), "1234[]", "{name}");
        }
        assert_eq!(world.copied(), [""; 0], "{name}");
    });
}

fn keys_of_windows() -> impl Iterator<Item = Key> {
    let codes = [LEFT, RIGHT, HOME, END, BACKSPACE, DELETE, INSERT];
    let named_keys = codes.map(|code| with(named(code), &[Modifier::Control]));
    let letters = ["a", "c", "x", "v", "z", "y"].map(control);
    let insert_with_shift = with(named(INSERT), &[Modifier::Shift]);
    letters
        .into_iter()
        .chain(named_keys)
        .chain([insert_with_shift])
}

#[test]
fn no_field_takes_the_keys_of_windows_on_macos() {
    in_each_field("", |name, world| {
        write(world, "12 34");
        world.press_and_let_go(named(BACKSPACE));
        for (key, shown_then) in [(command("z"), "12 34[]"), (command("a"), "[12 34]")] {
            assert_eq!(press(world, key), shown_then, "{name}");
            for key in keys_of_windows() {
                assert_eq!(press(world, key), shown_then, "{name}");
            }
        }
        assert_eq!(world.copied(), [""; 0], "{name}");
    });
}

#[test]
fn a_name_that_is_cut_and_pasted_is_saved() {
    let mut world = that_names_a_tab("");
    assert_eq!(shown(&world), "[탭 1]");
    assert_eq!(press(&mut world, command("x")), "[]");
    assert_eq!(press(&mut world, letter("a")), "a[]");
    assert_eq!(paste(&mut world, "탭 1"), "a탭 1[]");

    world.press_and_let_go(named(ENTER));

    assert_eq!(world.copied(), ["탭 1"]);
    assert_eq!(
        changes(&world),
        [&TabChange::Name {
            tab: TabNumber(1),
            name: "a탭 1".to_owned(),
        }]
    );
}

#[test]
fn a_name_that_was_written_over_comes_back_selected() {
    let mut world = that_names_a_tab("");
    world.type_text("ab");
    assert_eq!(press(&mut world, command("z")), "[탭 1]");
}

#[test]
fn a_field_that_opens_again_has_no_change_to_take_back() {
    let mut world = that_names_a_tab("");
    world.type_text("ab");
    world.press_and_let_go(named(ENTER));
    let named = Tab {
        name: "ab".to_owned(),
        ..tab(1)
    };
    world.tell_the_tabs(vec![named]);

    world.press_and_let_go(command("r"));

    assert_eq!(press(&mut world, command("z")), "[ab]");
}

#[test]
fn a_field_that_opens_again_has_nothing_to_do_again() {
    let mut world = that_names_a_tab("");
    world.type_text("ab");
    assert_eq!(press(&mut world, command("z")), "[탭 1]");
    world.press_and_let_go(named(ENTER));

    world.press_and_let_go(command("r"));

    assert_eq!(press(&mut world, command_and_shift("z")), "[탭 1]");
}

#[test]
fn a_find_bar_that_is_opened_anew_has_nothing_to_do_again() {
    let mut world = that_finds("");
    world.confirm("error");
    assert_eq!(press(&mut world, command("z")), "[]");
    assert_eq!(press(&mut world, command("f")), "[]");
    assert_eq!(press(&mut world, command_and_shift("z")), "[]");
}

#[test]
fn a_find_bar_that_is_opened_anew_has_no_change_to_take_back() {
    let mut world = that_finds("");
    write(&mut world, "error");
    assert_eq!(press(&mut world, command("f")), "[]");
    assert_eq!(press(&mut world, command("z")), "[]");
}
