#![cfg(test)]

use hanji_app::menus::{CommandForTabs, MenuItem};
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::{Appearance, Clipboard, Key, Modifier, Told};

use super::opened::{
    SHELL, hidden, hide, holder_that_starts_the_shell, in_the_cell, is_to_be_hidden, show, shown,
    shown_with,
};
use crate::finding::searched::{marks, word};
use crate::menus::entry;
use crate::names::field;
use crate::pressed_keys::{ENTER, ESCAPE, UP, command, control, letter, named, with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, row_of, tabs};

const NOT_HERE: &str = "빠른 터미널에서는 할 수 없어요. 탭이 있는 창에서 해 주세요";
const MILLISECONDS_UNTIL_A_NOTICE_IS_GONE: u64 = 10_000;

fn sizes_of_the_text(world: &World) -> Vec<f32> {
    world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::UseFonts(fonts) = order {
                Some(fonts.size)
            } else {
                None
            }
        })
        .collect()
}

fn with_command_and_shift(key: Key) -> Key {
    with(key, &[Modifier::Command, Modifier::Shift])
}

fn keys_for_the_main_window() -> Vec<Key> {
    let with_command = ["t", "o", "1", "9", "j", ","].map(command);
    let with_shift = [letter("r"), letter("j"), letter("u"), named(UP)].map(with_command_and_shift);
    with_command.into_iter().chain(with_shift).collect()
}

#[test]
fn each_key_for_the_main_window_shows_the_notice_and_reaches_no_program() {
    for key in keys_for_the_main_window() {
        let mut world = shown();

        world.press_and_let_go(key.clone());

        assert_eq!(world.notice(), Some(NOT_HERE), "{key:?}");
        assert_eq!(world.typed(SHELL), "", "{key:?}");
        assert_eq!(changes(&world), NO_CHANGE, "{key:?}");
        assert_eq!(world.labels(), [""; 0], "{key:?}");
        assert!(!is_to_be_hidden(&world), "{key:?}");
    }
}

#[test]
fn each_item_for_the_main_window_shows_the_notice_and_does_nothing() {
    for item in [
        MenuItem::MinimiseTheWindow,
        MenuItem::OpenTheSettings,
        MenuItem::ChooseTheComputer,
    ] {
        let mut world = shown();

        world.tell(Told::Chosen(item.number()));

        assert_eq!(world.notice(), Some(NOT_HERE), "{item:?}");
        assert!(!world.has_told(&Order::Act(Act::MinimiseTheWindow)));
        assert_eq!(world.labels(), [""; 0], "{item:?}");
    }
}

#[test]
fn an_item_for_tabs_does_what_its_key_does() {
    for (title, is_on) in [("새 탭", true), ("다음 탭", false), ("서랍 열기", false)] {
        let mut world = hidden(holder_that_starts_the_shell(), "");
        show(&mut world);
        let item = entry(&world, title);
        assert_eq!(item.is_enabled, is_on, "{title}");

        world.tell(Told::Chosen(item.number));

        assert_eq!(world.notice(), is_on.then_some(NOT_HERE), "{title}");
        assert_eq!(changes(&world), NO_CHANGE, "{title}");
    }
}

#[test]
fn the_item_to_close_hides_the_quick_terminal() {
    let mut world = shown();

    world.tell(Told::Chosen(
        MenuItem::ForTabs(CommandForTabs::Close).number(),
    ));

    assert!(is_to_be_hidden(&world));
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn the_notice_comes_again_with_the_next_key() {
    let mut world = shown();
    world.press_and_let_go(command("j"));
    world.wait(MILLISECONDS_UNTIL_A_NOTICE_IS_GONE);
    assert_eq!(world.notice(), None);

    world.press_and_let_go(command(","));

    assert_eq!(world.notice(), Some(NOT_HERE));
}

#[test]
fn the_key_to_close_hides_the_quick_terminal_and_closes_no_tab() {
    let mut world = shown();

    world.press_and_let_go(command("w"));

    assert!(is_to_be_hidden(&world));
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(world.typed(SHELL), "");
    assert_eq!(world.notice(), None);
}

#[test]
fn the_key_to_quit_ends_hanji_without_a_question() {
    let mut world = shown();

    world.press_and_let_go(command("q"));

    assert!(world.has_told(&Order::End));
    assert_eq!(world.labels(), [""; 0]);
    assert_eq!(world.typed(SHELL), "");
}

#[test]
fn a_selected_word_is_copied_and_pasted() {
    let mut world = shown();
    world.show_rows(SHELL, vec![row_of("ls -a")]);
    world.click(2, (in_the_cell(0, 0), &[]));
    world.forget();

    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), ["ls"]);
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text("ls".to_owned()));

    assert_eq!(world.typed(SHELL), "ls");
}

#[test]
fn several_lines_wait_for_the_answer_of_the_user() {
    let mut world = shown();

    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text("하나\n둘".to_owned()));

    let question = "2줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요";
    assert_eq!(world.labels(), [question, "붙여넣기", "취소"]);
    assert_eq!(world.typed(SHELL), "");
}

#[test]
fn a_word_is_looked_for_over_the_first_rows() {
    let mut world = shown();
    world.show(SHELL, &["", "", "", "", "error 1", "error 2"]);

    world.press_and_let_go(command("f"));
    world.type_text("error");

    assert_eq!(word(&world), "error");
    assert!(field(&world).unwrap().area.y < in_the_cell(0, 2).y);
    assert_eq!(marks(&world).len(), 2);
    assert_eq!(world.typed(SHELL), "");
}

#[test]
fn the_find_bar_is_open_with_its_word_at_the_next_showing() {
    let mut world = shown();
    world.press_and_let_go(command("f"));
    world.type_text("error");

    hide(&mut world);
    show(&mut world);
    world.type_text("s");

    assert_eq!(word(&world), "errors");
    assert_eq!(world.typed(SHELL), "");
    world.press_and_let_go(named(ESCAPE));
    world.type_text("a");
    assert_eq!(world.typed(SHELL), "a");
}

#[test]
fn the_text_is_made_larger() {
    let mut world = shown_with("(set-options! :font-size 14)");

    world.press_and_let_go(command("="));

    assert_eq!(sizes_of_the_text(&world), [15.0]);
}

#[test]
fn a_command_of_the_person_scrolls_to_the_first_rows() {
    let mut world = shown_with(
        "(define-command 'to-the-start (lambda () (scroll-to :start)))
         (bind-key \"cmd+up\" 'to-the-start)",
    );
    world.write_numbered_rows(SHELL, 100);

    world.press_and_let_go(with(named(UP), &[Modifier::Command]));

    assert_eq!(world.rows_shown(0)[0], "row 0");
}

#[test]
fn a_command_sees_a_window_of_this_computer_without_a_tab() {
    let entries = [
        "(equal? (get (view) :tabs) (list))",
        "(equal? (get (view) :selected) #f)",
        "(equal? (get (view) :focus) :agent)",
        "(equal? (get (get (view) :window) :width) 600)",
        "(equal? (get (get (view) :window) :height) 560)",
        "(equal? (get (get (view) :window) :focused) #t)",
        "(equal? (get (view) :appearance) :dark)",
        "(equal? (get (view) :connection) :attached)",
        "(equal? (get (view) :device) \"내 맥\")",
        "(equal? (get (view) :font-size) 20)",
        "(equal? (get (view) :first-file) \"~/.config/hanji/init.scm\")",
    ];
    for entry in entries {
        let mut world = shown_with(&format!(
            "(set-options! :font-size 20)
             (define-command 'look (lambda () (when {entry} (log-message \"as wanted\"))))
             (bind-key \"cmd+u\" 'look)"
        ));
        world.tell_the_tabs(tabs(2));
        world.change_the_window(|window| window.appearance = Appearance::Dark);

        world.press_and_let_go(command("u"));

        assert!(
            world.log_of_the_configuration().contains("as wanted"),
            "{entry}"
        );
    }
}

#[test]
fn a_control_key_goes_to_the_shell() {
    let mut world = shown();

    world.press_and_let_go(control("c"));

    assert_eq!(world.typed(SHELL), "\u{3}");
}

#[test]
fn hangul_is_composed_from_the_first_key_on() {
    let mut world = shown();

    world.compose("하");
    world.compose("한");
    assert_eq!(world.typed(SHELL), "");
    world.confirm("한");
    world.press_and_let_go(named(ENTER));

    assert_eq!(world.typed(SHELL), "한\r");
}

#[test]
fn a_composition_is_sent_once_when_the_quick_terminal_is_hidden() {
    let mut world = shown();
    world.compose("한");

    world.confirm("한");
    hide(&mut world);

    assert_eq!(world.typed(SHELL), "한");
}
