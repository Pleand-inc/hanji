#![cfg(test)]

use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{Item, LineKind, Picture};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Clipboard, Modifier, Told};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::viewer::FromViewer;

use crate::pressed_keys::{ENTER, ESCAPE, LEFT, TAB, command, control, letter, named, with};
use crate::world::{CELL, CORNER_OF_THE_TERMINALS, World, cell, tab, tabs, with_a_drawer};

fn last_picture(world: &World) -> &Picture {
    world
        .orders
        .iter()
        .rev()
        .find_map(|order| {
            if let Order::Draw { picture, .. } = order {
                Some(picture)
            } else {
                None
            }
        })
        .unwrap()
}

fn place_of_the_underline(world: &World) -> Option<(CellPlace, u16)> {
    last_picture(world).items.iter().find_map(|item| {
        if let Item::Line {
            point,
            cells,
            kind: LineKind::Straight,
            ..
        } = item
        {
            let columns = (point.x - CORNER_OF_THE_TERMINALS.x) / CELL.width;
            let rows = (point.y - CORNER_OF_THE_TERMINALS.y) / CELL.height;
            let place = CellPlace {
                row: (0..100).find(|row| f32::from(*row) >= rows)?,
                column: (0..100).find(|column| f32::from(*column) >= columns)?,
            };
            Some((place, *cells))
        } else {
            None
        }
    })
}

fn at(row: u16, column: u16) -> CellPlace {
    CellPlace { row, column }
}

#[test]
fn a_syllable_grows_at_the_cursor_and_is_sent_nowhere() {
    let mut world = World::of(tabs(1));
    world.cursor = (2, 1);
    world.show(10, &["", "", "abc"]);
    world.forget();
    for text in ["ㅎ", "하", "한"] {
        world.compose(text);
        assert_eq!(place_of_the_underline(&world), Some((at(2, 1), 2)));
    }
    world.compose("");
    assert_eq!(place_of_the_underline(&world), None);
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_composition_stays_in_the_row_and_follows_the_cursor_of_the_program() {
    let mut world = World::of(tabs(1));
    world.cursor = (0, 59);
    world.show(10, &["abc"]);
    world.compose("하");
    assert_eq!(place_of_the_underline(&world), Some((at(0, 58), 2)));
    world.cursor = (3, 4);
    let mut screen = world.screen_of(10, Vec::new());
    screen.cursor.is_shown = false;
    world.show_the_screen(screen);
    assert_eq!(place_of_the_underline(&world), Some((at(3, 4), 2)));
}

#[test]
fn a_key_that_ends_a_syllable_acts_once() {
    let keys = [
        (named(ENTER), "\r"),
        (named(TAB), "\t"),
        (named(ESCAPE), "\u{1B}"),
        (letter(" "), " "),
        (named(LEFT), "\u{1B}[D"),
        (control("c"), "\u{3}"),
        (with(letter("b"), &[Modifier::Option]), "\u{1B}b"),
    ];
    let mut world = World::of(tabs(1));
    for (key, bytes) in keys {
        world.forget();
        world.compose("한");
        world.tell_at_once(vec![
            Told::Text("한".to_owned()),
            Told::Composition(String::new()),
            Told::Key(key),
        ]);
        assert_eq!(world.typed(10), format!("한{bytes}"));
    }
}

#[test]
fn a_composition_goes_to_the_terminal_where_it_began_when_the_tab_changes() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.compose("한");
    world.press(command("2"));
    assert!(world.has_told(&Order::EndTheComposition));
    world.confirm("한");
    assert_eq!(world.holder.typed_into(20), b"");
    assert_eq!(world.typed(10), "한");
    world.compose("ㅎ");
    world.confirm("ㅎ");
    assert_eq!(world.typed(20), "ㅎ");
}

#[test]
fn a_composition_goes_to_the_agent_when_the_user_clicks_into_the_drawer() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.forget();
    let below = world.session.app.scene.terminals[1].area;
    world.compose("한");
    world.confirm("한");
    let point = Point {
        x: below.x + 5.0,
        y: below.y + 5.0,
    };
    world.click(1, (point, &[]));
    assert_eq!(world.holder.typed_into(11), b"");
    assert_eq!(world.typed(10), "한");
}

#[test]
fn a_click_in_the_text_begins_a_new_composition() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.compose("다");
    world.confirm("다");
    world.click(1, (cell(3, 3), &[]));
    world.compose("하");
    assert_eq!(world.typed(10), "다");
    assert!(place_of_the_underline(&world).is_some());
}

#[test]
fn a_composition_is_sent_once_when_another_app_becomes_active() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.compose("한");
    world.confirm("한");
    world.change_the_window(|window| window.is_active = false);
    world.change_the_window(|window| window.is_active = true);
    assert_eq!(world.typed(10), "한");
}

#[test]
fn a_composition_comes_before_a_paste_from_the_menu() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.compose("한");
    world.tell(Told::Chosen(5));
    assert!(world.has_told(&Order::EndTheComposition));
    world.confirm("한");
    world.give_the_clipboard(Clipboard::Text("글".to_owned()));
    assert_eq!(world.typed(10), "한글");
}

#[test]
fn a_composition_during_the_opening_of_a_tab_stays_with_the_terminal_before() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(command("t"));
    world.compose("ㅎ");
    world.compose("하");
    world.holder.take_the_tabs(tabs(2));
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
    world.confirm("하");
    assert_eq!(world.holder.typed_into(20), b"");
    assert_eq!(world.typed(10), "하");
}

#[test]
fn a_composition_whose_terminal_is_gone_is_dropped() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.compose("하");
    world.tell_the_tabs(vec![tab(2)]);
    assert_eq!(place_of_the_underline(&world), None);
    world.confirm("하");
    assert_eq!(world.holder.typed_into(20), b"");
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_word_ends_when_another_device_closes_its_tab_after_a_finished_syllable() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.confirm("한");
    world.tell_the_tabs(vec![tab(1), tab(2)]);
    assert!(!world.has_told(&Order::EndTheComposition));
    world.tell_the_tabs(vec![tab(2)]);
    assert!(world.has_told(&Order::EndTheComposition));
    world.confirm("국");
    assert_eq!(world.typed(20), "국");
}

#[test]
fn a_word_ends_before_a_paste_from_the_menu_and_a_key_leaves_none_to_end() {
    for (key, is_ended_by_the_app) in [(None, true), (Some(letter(" ")), false)] {
        let mut world = World::of(tabs(1));
        world.forget();
        world.confirm("한");
        if let Some(key) = key {
            world.press_and_let_go(key);
        }
        world.tell(Told::Chosen(5));
        assert_eq!(
            world.has_told(&Order::EndTheComposition),
            is_ended_by_the_app
        );
    }
}

#[test]
fn a_field_shows_a_composition_and_saves_it_with_one_enter() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(command("r"));
    world.compose("결");
    world.confirm("결");
    for text in ["ㅈ", "저", "제"] {
        world.compose(text);
        let is_shown = last_picture(&world).items.iter().any(|item| {
            matches!(item, Item::Field(field)
                if field.before == "결" && field.composition == text)
        });
        assert!(is_shown);
    }
    world.tell_at_once(vec![
        Told::Text("제".to_owned()),
        Told::Composition(String::new()),
        Told::Key(named(ENTER)),
    ]);
    let names: Vec<&TabChange> = world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message {
                Some(&asked.change)
            } else {
                None
            }
        })
        .collect();
    let name = "결제".to_owned();
    let tab = TabNumber(1);
    assert_eq!(names, [&TabChange::Name { tab, name }]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_click_into_a_terminal_closes_the_field_with_its_composition() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(command("r"));
    world.compose("ㅎ");
    world.press_at(1, (cell(3, 3), &[]));
    world.confirm("ㅎ");
    world.let_go_at(1, (cell(3, 3), &[]));
    assert_eq!(world.holder.typed_into(10), b"");
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
}
