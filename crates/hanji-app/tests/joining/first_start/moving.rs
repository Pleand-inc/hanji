#![cfg(test)]

use super::shown::{HOME, OTHER, TAKE, offered, stands, that_asks, that_asks_after_tabs_in};
use crate::failed_starts::folders_of_the_openings;
use crate::menus_of_commands::{end_the_panel, last_panel};
use crate::pressed_keys::{DOWN, ENTER, ESCAPE, TAB, letter, named, released, repeated};
use crate::settings::moving::{ACCENT, line_of_the_keys, reached_in};
use crate::settings::shown::press_the_key_of_the_settings;

const USED: &str = "workspace, ~/workspace";
const CHOSEN_HOME: &str = "홈 폴더, ~/, 고름";

#[test]
fn the_keys_go_through_the_folders_and_the_button() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    assert_eq!(line_of_the_keys(&world), None);
    let first = offered(&world)[0].to_owned();
    for (key, place) in [
        (DOWN, first.as_str()),
        (DOWN, HOME),
        (TAB, OTHER),
        (TAB, TAKE),
        (TAB, first.as_str()),
    ] {
        world.press_and_let_go(named(key));
        assert_eq!(reached_in(&world), Some(place));
        assert_eq!(line_of_the_keys(&world).unwrap().1, ACCENT);
    }
}

#[test]
fn space_does_nothing_before_a_step() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    let before = world.elements().to_vec();
    world.press_and_let_go(letter(" "));
    assert_eq!(world.elements(), before);
}

#[test]
fn a_held_enter_chooses_the_folder_and_does_not_start() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    for key in [named(DOWN), named(DOWN)] {
        world.press_and_let_go(key);
    }
    world.press(named(ENTER));
    world.press(repeated(named(ENTER)));
    world.press(released(named(ENTER)));
    assert!(stands(&world));
    assert_eq!(offered(&world), [USED, CHOSEN_HOME]);
    assert_eq!(folders_of_the_openings(&world), [""; 0]);
}

#[test]
fn a_place_of_the_settings_is_none_of_the_first_start_that_comes_after_them() {
    let mut world = that_asks(1);
    press_the_key_of_the_settings(&mut world);
    world.press_and_let_go(named(TAB));
    assert!(line_of_the_keys(&world).is_some());
    world.press_and_let_go(named(ESCAPE));
    assert!(stands(&world));
    assert_eq!(line_of_the_keys(&world), None);
    world.press_and_let_go(named(TAB));
    assert_eq!(reached_in(&world), Some(offered(&world)[0]));
}

#[test]
fn space_chooses_the_folder_and_the_line_stays() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    for key in [named(DOWN), named(DOWN), letter(" ")] {
        world.press_and_let_go(key);
    }
    assert_eq!(offered(&world), [USED, CHOSEN_HOME]);
    assert_eq!(reached_in(&world), Some(CHOSEN_HOME));
}

#[test]
fn enter_chooses_the_reached_folder_first_and_starts_there_after_it() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    for key in [DOWN, DOWN, ENTER] {
        world.press_and_let_go(named(key));
    }
    assert!(stands(&world));
    assert_eq!(offered(&world), [USED, CHOSEN_HOME]);
    assert_eq!(line_of_the_keys(&world), None);

    world.press_and_let_go(named(ENTER));
    assert!(!stands(&world));
    assert_eq!(folders_of_the_openings(&world), ["~/"]);
}

#[test]
fn the_line_goes_with_the_folder_that_the_panel_adds_to_the_rows() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    for key in [named(DOWN), named(DOWN), named(DOWN), letter(" ")] {
        world.press_and_let_go(key);
    }
    assert!(last_panel(&world).is_some());
    assert_eq!(reached_in(&world), Some(OTHER));

    let other = world.folder.join("other");
    end_the_panel(&mut world, other.to_str());
    assert_eq!(offered(&world).len(), 3);
    assert_eq!(line_of_the_keys(&world), None);
    world.press_and_let_go(named(DOWN));
    assert_eq!(reached_in(&world), Some(offered(&world)[0]));
}
