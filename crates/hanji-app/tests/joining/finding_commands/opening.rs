#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Key, Modifier, Modifiers, Told};
use hanji_protocol::tabs::TabChange;

use super::palette::{is_open, opened_over, press_the_key_of_the_palette, text_of_the_field};
use crate::as_shipped::middle_of;
use crate::first_start;
use crate::menus::entry;
use crate::menus_of_commands::{last_menu, last_panel};
use crate::names::{field, names_asked_for};
use crate::pressed_keys::{ESCAPE, command, letter, named, with};
use crate::settings::shown::{
    are_open, opened_with as with_open_settings, started_as_shipped, started_with,
};
use crate::shapes_of_the_mouse::is_asked_about_a_paste;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tabs};

const ITEM: &str = "명령 찾기";

fn chooses_the_item(world: &mut World) {
    world.tell(Told::Chosen(MenuItem::FindACommand.number()));
}

fn that_opens_and_then_the_palette(opens: &str) -> World {
    let init = format!(
        "(define-command 'open-both (lambda () (begin {opens} (open-command-palette))))
         (bind-key \"cmd+e\" 'open-both)"
    );
    let mut world = started_with(tabs(1), &[("init.scm", &init)]);
    world.press_and_let_go(command("e"));
    world
}

#[test]
fn the_key_opens_the_palette_over_a_terminal_that_goes_on_and_gets_no_byte() {
    let mut world = opened_over(tabs(1));

    world.type_text("a");
    world.show(10, &["line 1", "line 2"]);

    assert!(is_open(&world));
    assert_eq!(text_of_the_field(&world), "a");
    assert_eq!(world.rows_shown(0)[..2], ["line 1", "line 2"]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_settings_stay_open_under_the_palette() {
    let mut world = with_open_settings(tabs(1), &[]);

    press_the_key_of_the_palette(&mut world);
    assert!(is_open(&world) && are_open(&world));
    world.press_and_let_go(named(ESCAPE));

    assert!(!is_open(&world) && are_open(&world));
}

#[test]
fn the_palette_opens_in_a_window_without_a_tab() {
    assert!(is_open(&opened_over(Vec::new())));
}

fn ends_the_field_that_a_key_opens(opens_a_field: Key, opens_the_palette: fn(&mut World)) {
    let mut world = started_with(tabs(1), &[]);
    world.press_and_let_go(opens_a_field);
    world.press_and_let_go(command("a"));
    world.type_text("error");
    assert_eq!(text_of_the_field(&world), "error");

    opens_the_palette(&mut world);
    assert!(is_open(&world));
    assert_eq!(text_of_the_field(&world), "");
    world.press_and_let_go(named(ESCAPE));

    assert_eq!(field(&world), None);
    assert_eq!(names_asked_for(&world), [""; 0]);
}

#[test]
fn an_open_find_bar_and_the_field_of_a_name_end_when_the_palette_opens() {
    let rename = with(letter("r"), &[Modifier::Command, Modifier::Shift]);

    ends_the_field_that_a_key_opens(command("f"), press_the_key_of_the_palette);
    ends_the_field_that_a_key_opens(rename, chooses_the_item);
}

#[test]
fn a_syllable_that_is_composed_in_the_terminal_ends_when_the_palette_opens() {
    let mut world = started_with(tabs(1), &[]);
    world.compose("하");

    press_the_key_of_the_palette(&mut world);

    assert!(is_open(&world));
    assert!(world.has_told(&Order::EndTheComposition));
    world.confirm("하");
    assert_eq!(text_of_the_field(&world), "");
    assert_eq!(world.typed(10), "하");
}

#[test]
fn a_selection_that_is_being_dragged_ends_where_the_pointer_was_when_the_palette_opens() {
    let mut world = started_with(tabs(1), &[]);
    world.write_numbered_rows(10, 20);
    let terminal = world.area_of_the_terminal(0);
    let at = |across: f32, down: f32| Point {
        x: terminal.x + across,
        y: terminal.y + down,
    };
    let selection = |world: &World| world.session.app.scene.terminals[0].selection;
    world.press_at(1, (at(10.0, 10.0), &[]));
    world.drag_to((at(60.0, 10.0), &[]));
    let selected = selection(&world);
    assert!(selected.is_some());

    press_the_key_of_the_palette(&mut world);
    world.drag_to((at(60.0, 50.0), &[]));
    world.let_go_at(1, (at(60.0, 50.0), &[]));

    assert!(is_open(&world));
    assert_eq!(selection(&world), selected);
}

#[test]
fn a_tab_that_is_being_dragged_stays_in_its_place_when_the_palette_opens() {
    let mut world = started_with(tabs(3), &[]);
    let middle_of_the_tab = |name: &str| {
        let mut elements = world.elements().iter();
        middle_of(elements.find(|held| held.label == name).unwrap().area)
    };
    let (first, last) = (middle_of_the_tab("탭 1"), middle_of_the_tab("탭 3"));
    let under_the_last = Point {
        y: last.y + 10.0,
        ..last
    };
    world.press_at(1, (first, &[]));
    world.drag_to((under_the_last, &[]));

    press_the_key_of_the_palette(&mut world);
    world.let_go_at(1, (under_the_last, &[]));

    assert!(is_open(&world));
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn no_palette_opens_over_a_question_or_the_first_start() {
    let mut asked = started_with(tabs(1), &[]);
    is_asked_about_a_paste(&mut asked);
    let mut in_the_first_start = first_start::shown::that_asks(1);
    for world in [&mut asked, &mut in_the_first_start] {
        let labels = |world: &World| world.labels().join(", ");
        let before = labels(world);

        chooses_the_item(world);

        assert_eq!(labels(world), before);
        assert_eq!(world.notice(), None);
    }
}

#[test]
fn no_palette_opens_right_after_a_menu_or_a_panel_of_the_same_command() {
    let menu = that_opens_and_then_the_palette("(show-menu (list (list \"새 탭\" 'new-tab)))");
    let panel = that_opens_and_then_the_palette("(choose-folder \"폴더\" 'open-tab-in)");
    let fonts = that_opens_and_then_the_palette("(choose-font 'use-font-family)");

    assert_eq!(last_menu(&menu), Some(vec!["새 탭"]));
    assert!(last_panel(&panel).is_some());
    assert!(fonts.has_told(&Order::AskForTheFontsOfOneWidth));
    for world in [&menu, &panel, &fonts] {
        assert!(!is_open(world));
        assert_eq!(world.notice(), None);
    }
}

#[test]
fn the_item_of_the_menu_shows_the_key_of_the_palette_and_opens_it() {
    let rebound = "(bind-key \"cmd+k\" 'open-command-palette)";
    for (init, key, held) in [
        ("", "p", &[Modifier::Command, Modifier::Shift][..]),
        (rebound, "k", &[Modifier::Command]),
    ] {
        let mut world = started_as_shipped(tabs(1), &[("init.scm", init)]);
        let item = entry(&world, ITEM);
        assert_eq!(
            (item.key, item.modifiers),
            (key.to_owned(), Modifiers::of(held))
        );

        world.tell(Told::Chosen(item.number));

        assert!(is_open(&world));
    }
}

#[test]
fn the_item_of_the_menu_runs_the_command_that_the_person_defined_anew() {
    let anew = "(define-command 'open-command-palette (lambda () (open-tab)))";
    let mut world = started_with(tabs(1), &[("init.scm", anew)]);

    chooses_the_item(&mut world);

    assert!(!is_open(&world));
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
}
