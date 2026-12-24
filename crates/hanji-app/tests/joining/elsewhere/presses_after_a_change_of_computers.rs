#![cfg(test)]

use hanji_app::others::press::Chosen;
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::tabs::Tab;
use hanji_protocol::viewer::FromViewer;

use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::command;
use crate::world::tabs;

const CLOSE: &str = "닫기";
const NEW_TAB: &str = "새 탭";
const STEPS_OF_AN_ACT: usize = 50;

fn tells_its_tabs_just_before_it_changes(others: &mut WorldWithOthers, tabs: Vec<Tab>) {
    let at_work = Chosen::Another(others.device(AT_WORK));
    others.world.session.choose_the_computer(at_work);
    others.wait_until("the tabs of the other computer", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 1
    });
    assert!(!others.shows(AT_WORK));
    others.lets_the_elements_be_told();
    others.world.tell_the_tabs(tabs);
    if !others.world.has_told_its_elements() {
        others.lets_the_elements_be_told();
    }
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    others.wait_until("the other computer", |others| {
        others.shows(AT_WORK) && others.world.labels().contains(&"회사 맥 1")
    });
    assert_eq!(others.world.shown_tab(), Some(1));
    assert!(!others.world.has_told_its_elements());
}

fn asked_the_other_one_for_a_change(others: &mut WorldWithOthers) -> bool {
    others.steps(STEPS_OF_AN_ACT);
    let heard = &others.computer(AT_WORK).holder.heard;
    heard
        .iter()
        .any(|message| matches!(message, FromViewer::ChangeTabs(_)))
}

fn asks_whether_to_close_the_tab(others: &mut WorldWithOthers) {
    let needs_an_answer = Refusal::NeedsConfirmation(WouldStop::TheAgent);
    others.world.press_and_let_go(command("w"));
    others.world.holder.refuse_the_last(needs_an_answer);
    others.world.settle();
    assert!(others.world.labels().contains(&CLOSE));
}

#[test]
fn the_told_row_of_a_tab_of_this_computer_shows_no_tab_of_the_other_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    tells_its_tabs_just_before_it_changes(&mut others, tabs(3));
    others.world.press_what_was_told_as("탭 3");
    others.steps(STEPS_OF_AN_ACT);
    assert_eq!(others.world.shown_tab(), Some(1));
}

#[test]
fn the_told_button_of_this_computer_without_a_tab_opens_none_on_the_other_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    tells_its_tabs_just_before_it_changes(&mut others, Vec::new());
    others.world.press_what_was_told_as(NEW_TAB);
    assert!(!asked_the_other_one_for_a_change(&mut others));
}

#[test]
fn the_told_answer_about_a_tab_of_this_computer_closes_none_of_the_other_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    asks_whether_to_close_the_tab(&mut others);
    tells_its_tabs_just_before_it_changes(&mut others, tabs(3));
    others.world.press_and_let_go(command("w"));
    others.wait_until("the request at the other computer", |others| {
        let heard = &others.computer(AT_WORK).holder.heard;
        heard
            .iter()
            .any(|message| matches!(message, FromViewer::ChangeTabs(_)))
    });
    let holder = &mut others.computer_mut(AT_WORK).holder;
    holder.refuse_the_last(Refusal::NeedsConfirmation(WouldStop::TheAgent));
    holder.heard.clear();
    others.wait_until("the question of the other computer", |others| {
        others.world.labels().contains(&CLOSE)
    });
    assert!(others.world.has_told_an_element("탭 3"));
    others.world.press_what_was_told_as(CLOSE);
    assert!(!asked_the_other_one_for_a_change(&mut others));
    assert!(others.world.labels().contains(&CLOSE));
}
