#![cfg(test)]

use hanji_protocol::answer::{Refusal, WouldStop};

use super::device::remove;
use super::trusting::{OF_A_COLLEAGUE, founds_an_organisation_with_a_colleague};
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};
use crate::pressed_keys::command;

const REMOVED: &str = "옛 맥";
const QUESTION: &str = "탭을 닫을까요? 에이전트의 작업이 중단되고, 되돌릴 수 없어요";
const ONLY_WITH_THE_SAME_DIGITS: &str =
    "그 기기에 같은 숫자가 보일 때만 이 컴퓨터를 열게 해 주세요";
const LET_IT_OPEN: &str = "이 컴퓨터 열게 하기";
const STEPS_OF_AN_ACT: usize = 50;

fn with_the_list_told() -> (WorldWithOthers, [&'static str; 2]) {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP, REMOVED]);
    others.open_the_list();
    let labels = others.panel();
    let place_of = |name: &str| labels.iter().position(|label| label == name);
    let mut in_their_order = [LAPTOP, REMOVED];
    in_their_order.sort_by_key(|name| place_of(name));
    others.lets_the_elements_be_told();
    (others, in_their_order)
}

fn leaves_the_list_behind_what_was_told(others: &mut WorldWithOthers, name: &str) {
    let device = others.device(name);
    others.states_while_the_time_stands(AT_WORK, remove(device));
    assert!(!others.world.labels().contains(&name));
    assert!(!others.world.has_told_its_elements());
}

fn has_an_open_panel(others: &WorldWithOthers) -> bool {
    others.world.session.app.a_question_or_field_takes_the_keys
}

#[test]
fn the_told_row_of_a_computer_opens_it_after_another_left_the_list_above_it() {
    let (mut others, [above, below]) = with_the_list_told();
    others.puts_a_screen(below, (10, &[below]));
    leaves_the_list_behind_what_was_told(&mut others, above);
    others.world.press_what_was_told_as(below);
    others.wait_until("the pressed computer", |others| others.shows(below));
}

#[test]
fn the_told_row_of_a_computer_that_left_the_list_does_nothing() {
    let (mut others, [above, _]) = with_the_list_told();
    leaves_the_list_behind_what_was_told(&mut others, above);
    others.world.press_what_was_told_as(above);
    others.steps(STEPS_OF_AN_ACT);
    assert!(has_an_open_panel(&others));
    assert!(!others.shows(above));
    assert_eq!(others.world.notice(), None);
}

#[test]
fn a_second_press_of_the_button_that_leads_to_a_question_does_not_answer_it() {
    let mut others = WorldWithOthers::of(&[]);
    founds_an_organisation_with_a_colleague(&mut others);
    others.open_the_list();
    others.press_beside(OF_A_COLLEAGUE, "관리");
    others.lets_the_elements_be_told();
    others.world.press_what_was_told_as(LET_IT_OPEN);
    others.world.press_what_was_told_as(LET_IT_OPEN);
    others.steps(STEPS_OF_AN_ACT);
    assert!(others.panel_shows(ONLY_WITH_THE_SAME_DIGITS));
    assert_eq!(others.trust.acts, []);
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn a_row_of_the_agent_list_beside_the_open_list_shows_no_tab() {
    let (mut others, _) = with_the_list_told();
    others.world.press_what_was_told_as("탭 2");
    assert_eq!(others.world.shown_tab(), Some(1));
    assert!(has_an_open_panel(&others));
}

#[test]
fn a_row_of_the_list_below_an_open_question_opens_no_computer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.world.press_and_let_go(command("w"));
    others.open_the_list();
    let needs_an_answer = Refusal::NeedsConfirmation(WouldStop::TheAgent);
    others.world.holder.refuse_the_last(needs_an_answer);
    others.world.settle();
    others.lets_the_elements_be_told();
    assert!(others.world.labels().contains(&QUESTION));
    others.world.press_what_was_told_as(AT_WORK);
    assert!(others.world.labels().contains(&AT_WORK));
    assert!(others.world.labels().contains(&QUESTION));
}
