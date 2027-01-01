#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::viewer::FromViewer;

use super::shown::{are_open, press_the_key_of_the_settings, started_with};
use crate::as_shipped::{area_of_the_row, middle_of_the_row};
use crate::drawn::{fills_of, last_picture};
use crate::pressed_keys::{ESCAPE, command, named};
use crate::world::{World, tab, tabs, with_a_drawer};

fn is_told_of_a_room(message: &FromViewer) -> bool {
    matches!(message, FromViewer::Show(_) | FromViewer::Size(_))
}

fn grounds_of_the_rows(world: &World) -> [Vec<Color>; 2] {
    ["탭 1", "탭 2"].map(|label| fills_of(last_picture(world), area_of_the_row(world, label)))
}

#[test]
fn the_settings_take_the_place_of_both_terminals_and_the_agent_goes_on() {
    let mut world = started_with(vec![with_a_drawer(tab(1)), tab(2)], &[]);
    world.show(10, &["before"]);
    world.forget();
    let row = middle_of_the_row(&world, "탭 2");
    let place_of_both = world.session.app.place_of_the_terminals.unwrap();

    press_the_key_of_the_settings(&mut world);
    world.show(10, &["after"]);

    assert!(are_open(&world));
    assert_ne!(fills_of(last_picture(&world), place_of_both), []);
    assert_eq!(world.session.app.scene.terminals.len(), 0);
    assert_eq!(middle_of_the_row(&world, "탭 2"), row);
    assert!(!world.holder.heard.iter().any(is_told_of_a_room));
    world.press_and_let_go(named(ESCAPE));
    assert_eq!(world.rows_shown(0)[0], "after");
}

#[test]
fn no_row_of_a_tab_is_marked_while_the_settings_are_open() {
    let mut world = started_with(tabs(2), &[]);
    world.press_and_let_go(command("2"));
    let [at_rest, marked] = grounds_of_the_rows(&world);
    assert_ne!(at_rest, marked);

    press_the_key_of_the_settings(&mut world);
    assert!(are_open(&world));
    assert_eq!(
        grounds_of_the_rows(&world),
        [at_rest.clone(), at_rest.clone()]
    );

    world.press_and_let_go(named(ESCAPE));
    assert_eq!(grounds_of_the_rows(&world), [at_rest, marked]);
}

#[test]
fn the_item_opens_the_settings_without_a_tab() {
    let mut world = started_with(Vec::new(), &[]);
    world.tell(Told::Chosen(MenuItem::OpenTheSettings.number()));
    assert_eq!(world.shown_tab(), None);
    assert!(are_open(&world));
}
