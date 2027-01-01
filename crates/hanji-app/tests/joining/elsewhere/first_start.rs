#![cfg(test)]

use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::first_start::shown::stands;
use crate::pressed_keys::{ESCAPE, named};
use crate::typing::{NO_CHANGE, changes};

const OF_THIS_COMPUTER: &str = "탭 1";

#[test]
fn the_panel_of_the_computers_stands_beside_the_list_until_it_is_closed() {
    let mut others = WorldWithOthers::that_asks_for_the_folder(&[AT_WORK]);
    assert!(stands(&others.world));
    others.open_the_list();
    assert!(!stands(&others.world));
    assert!(others.world.labels().contains(&OF_THIS_COMPUTER));
    others.world.press_and_let_go(named(ESCAPE));
    assert!(stands(&others.world));
    assert_eq!(changes(&others.world), NO_CHANGE);
}

#[test]
fn no_first_tab_opens_while_the_panel_stands_in_the_place_of_the_question() {
    let mut others = WorldWithOthers::that_asks_for_the_folder(&[AT_WORK]);
    others.world.tell_the_tabs(Vec::new());
    others.world.forget();
    others.open_the_list();
    others.steps(50);
    others.world.press_and_let_go(named(ESCAPE));
    others.steps(50);
    assert!(stands(&others.world));
    assert_eq!(changes(&others.world), NO_CHANGE);
}

#[test]
fn another_computer_is_shown_without_the_question_which_waits_at_this_one() {
    let mut others = WorldWithOthers::that_asks_for_the_folder(&[AT_WORK]);
    others.attach_to(AT_WORK);
    assert!(!stands(&others.world));
    assert!(others.world.labels().contains(&"회사 맥 1"));
    others.choose_this_computer();
    others.wait_until("the question at this computer", |others| {
        stands(&others.world)
    });
}
