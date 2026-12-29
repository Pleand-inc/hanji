#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::{Modifier, Told};
use hanji_protocol::tabs::Tab;
use hanji_protocol::viewer::FromViewer;

use super::searched::{bar, find, over_the_first_rows_of, word};
use crate::holder_of_a_test::HolderOfATest;
use crate::names::{field, names_asked_for};
use crate::pressed_keys::{command, letter, with};
use crate::world::{World, tab, tabs, with_a_drawer};

const WAYS_TO_OPEN: [fn(&mut World); 2] = [
    |world| world.press_and_let_go(command("f")),
    |world| world.tell(Told::Chosen(MenuItem::Find.number())),
];

fn is_told_of_a_room(message: &FromViewer) -> bool {
    matches!(message, FromViewer::Show(_))
}

#[test]
fn the_bar_stands_over_the_first_rows_of_the_agent_terminal_and_tells_no_program() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.forget();

    world.press_and_let_go(command("f"));
    world.type_text("error");

    let of_the_agent = world.area_of_the_terminal(0);
    assert_eq!(bar(&world), Some(over_the_first_rows_of(of_the_agent)));
    assert_eq!(word(&world), "error");
    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(world.holder.typed_into(11), b"");
    assert!(!world.holder.heard.iter().any(is_told_of_a_room));
}

#[test]
fn the_key_and_the_item_open_an_empty_bar_over_the_drawer_that_has_the_keyboard() {
    for open in WAYS_TO_OPEN {
        let mut world = World::of(vec![with_a_drawer(tab(1))]);
        let in_the_drawer = world.in_the_drawer(1, 1);
        world.click(1, (in_the_drawer, &[]));

        open(&mut world);

        let of_the_drawer = world.area_of_the_terminal(1);
        assert_eq!(bar(&world), Some(over_the_first_rows_of(of_the_drawer)));
        assert_eq!(word(&world), "");
    }
}

#[test]
fn a_key_of_the_user_opens_the_bar_through_its_command() {
    let bound = r#"(define-command 'find (lambda () (open-find)))
        (bind-key "cmd+shift+f" 'find)"#;
    let mut world = World::with(HolderOfATest::with(tabs(1)), bound);

    world.press_and_let_go(with(letter("f"), &[Modifier::Command, Modifier::Shift]));

    let of_the_agent = world.area_of_the_terminal(0);
    assert_eq!(bar(&world), Some(over_the_first_rows_of(of_the_agent)));
}

#[test]
fn the_item_ends_the_renaming_of_a_tab_without_a_change_and_opens_the_bar() {
    let mut world = World::of(vec![Tab {
        name: "결제".to_owned(),
        ..tab(1)
    }]);
    world.press_and_let_go(command("r"));
    world.tell(Told::Text("정산".to_owned()));
    assert_eq!(word(&world), "정산");

    world.tell(Told::Chosen(MenuItem::Find.number()));

    let of_the_agent = world.area_of_the_terminal(0);
    assert_eq!(names_asked_for(&world), [""; 0]);
    assert!(world.labels().contains(&"결제"));
    assert_eq!(bar(&world), Some(over_the_first_rows_of(of_the_agent)));
    assert!(of_the_agent.x <= field(&world).unwrap().area.x);
}

#[test]
fn the_key_in_an_open_bar_begins_with_another_word() {
    let mut world = World::of(tabs(1));

    find(&mut world, "error");
    find(&mut world, "warning");

    assert_eq!(word(&world), "warning");
}

#[test]
fn the_bar_takes_the_place_of_the_settings_over_the_drawer_that_had_the_keyboard() {
    for open in WAYS_TO_OPEN {
        let mut world = World::of(vec![with_a_drawer(tab(1))]);
        let in_the_drawer = world.in_the_drawer(1, 1);
        world.click(1, (in_the_drawer, &[]));
        world.press_and_let_go(command(","));
        assert!(world.labels().contains(&"설정"));

        open(&mut world);
        world.type_text("error");

        assert!(!world.labels().contains(&"설정"));
        let of_the_drawer = world.area_of_the_terminal(1);
        assert_eq!(bar(&world), Some(over_the_first_rows_of(of_the_drawer)));
        assert_eq!(word(&world), "error");
    }
}

#[test]
fn no_bar_opens_without_a_tab() {
    for open in WAYS_TO_OPEN {
        let mut world = World::of(Vec::new());

        open(&mut world);

        assert_eq!(bar(&world), None);
    }
}

#[test]
fn settings_without_a_tab_stay_where_no_bar_can_open() {
    for open in WAYS_TO_OPEN {
        let mut world = World::of(Vec::new());
        world.press_and_let_go(command(","));

        open(&mut world);

        assert_eq!(bar(&world), None);
        assert!(world.labels().contains(&"설정"));
    }
}
