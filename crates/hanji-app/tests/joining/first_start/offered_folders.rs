#![cfg(test)]

use super::shown::{CHOSEN_HOME, HOME, OTHER, offered, stands, that_asks, that_asks_after_tabs_in};
use crate::as_shipped::click_the_button;
use crate::menus_of_commands::{end_the_panel, last_panel};
use crate::typing::{NO_CHANGE, changes};
use crate::world::World;

const SHOP: &str = "shop, ~/shop";
const CHOSEN_SHOP: &str = "shop, ~/shop, 고름";
const WORKSPACE: &str = "workspace, ~/workspace";
const CHOSEN_WORKSPACE: &str = "workspace, ~/workspace, 고름";

fn choose_in_the_panel(world: &mut World, below_the_home: &str) {
    click_the_button(world, OTHER);
    let folder = world.folder.join(below_the_home);
    end_the_panel(world, folder.to_str());
}

#[test]
fn the_last_three_folders_stand_over_the_home_folder() {
    let world = that_asks_after_tabs_in(&["~/work/d", "~/c", "~/b", "~/a"], 0);
    assert_eq!(
        offered(&world),
        ["d, ~/work/d, 고름", "c, ~/c", "b, ~/b", HOME]
    );
}

#[test]
fn a_home_folder_that_was_used_before_stands_once_and_under_the_others() {
    let world = that_asks_after_tabs_in(&["~/", "~/b", "~/shop", "~/a"], 0);
    assert_eq!(offered(&world), ["b, ~/b, 고름", SHOP, "a, ~/a", HOME]);
}

#[test]
fn a_press_on_a_folder_moves_the_choice_and_opens_nothing() {
    let mut world = that_asks_after_tabs_in(&["~/shop"], 0);
    assert_eq!(offered(&world), [CHOSEN_SHOP, HOME]);
    click_the_button(&mut world, HOME);
    assert_eq!(offered(&world), [SHOP, CHOSEN_HOME]);
    assert!(stands(&world));
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn a_folder_of_the_panel_stands_over_the_others_until_the_next_one_of_the_panel() {
    let mut world = that_asks(0);
    choose_in_the_panel(&mut world, "workspace");
    let text = &last_panel(&world).unwrap().text;
    assert_eq!(text, "Claude를 시작할 폴더를 골라 주세요");
    assert_eq!(offered(&world), [CHOSEN_WORKSPACE, HOME]);

    click_the_button(&mut world, HOME);
    assert_eq!(offered(&world), [WORKSPACE, CHOSEN_HOME]);

    choose_in_the_panel(&mut world, "shop");
    assert_eq!(offered(&world), [CHOSEN_SHOP, HOME]);
}

#[test]
fn a_folder_of_the_panel_that_is_offered_already_is_chosen_in_its_place() {
    let mut world = that_asks_after_tabs_in(&["~/shop"], 0);
    choose_in_the_panel(&mut world, "");
    assert_eq!(offered(&world), [SHOP, CHOSEN_HOME]);
}

#[test]
fn a_panel_that_is_cancelled_leaves_the_folders_and_the_choice() {
    let mut world = that_asks_after_tabs_in(&["~/shop"], 0);
    click_the_button(&mut world, HOME);
    click_the_button(&mut world, OTHER);
    end_the_panel(&mut world, None);
    assert_eq!(offered(&world), [SHOP, CHOSEN_HOME]);
}
