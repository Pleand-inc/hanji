#![cfg(test)]

use hanji_configuration::pipe::told::Clipboard;
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::world::{LONGEST_WAIT_FOR_THE_ELEMENTS, World, tab, tabs};

const NEW_TAB: &str = "새 탭";
const CLOSE: &str = "닫기";
const NO_SUCH_TAB: &str = "명령이 거절됐어요: no-such-tab";
const PASTE: &str = "붙여넣기";
const MILLISECONDS_BETWEEN_TWO_PRESSES: u64 = 200;
const MILLISECONDS_OF_A_DOUBLE_CLICK: u64 = 100;
const WITH_THE_BUTTON_BELOW_THE_LIST: &str = r#"
(column
  (row :grow 1
    (agent-list :width 200)
    (agent-terminal :grow 1))
  (row :height 20 :on-click '(new-tab) (text "새 탭")))
"#;

fn whose_tabs_were_told_just_now(tabs: Vec<Tab>) -> World {
    let holder = HolderOfATest::with(vec![tab(9)]);
    let mut world = World::with_the_window(holder, WITH_THE_BUTTON_BELOW_THE_LIST);
    world.tell_the_tabs(tabs);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    assert!(world.has_told_its_elements());
    world.forget();
    world
}

fn changes_behind_what_was_told(world: &mut World, tabs: Vec<Tab>) {
    world.tell_the_tabs(tabs);
    assert!(!world.has_told_its_elements());
}

fn changes_asked_for(world: &World) -> Vec<&TabChange> {
    let heard = world.holder.heard.iter();
    heard
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message {
                Some(&asked.change)
            } else {
                None
            }
        })
        .collect()
}

fn asks_for_a_new_tab_alone(world: &World) -> bool {
    matches!(changes_asked_for(world)[..], [TabChange::Open(_)])
}

#[test]
fn a_press_of_the_button_before_the_layout_changes_opens_a_tab() {
    let mut world = whose_tabs_were_told_just_now(tabs(2));
    world.press_what_was_told_as(NEW_TAB);
    assert!(asks_for_a_new_tab_alone(&world));
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn each_of_five_presses_within_a_second_opens_a_tab() {
    let mut world = whose_tabs_were_told_just_now(tabs(1));
    for opened in 2..=6 {
        world.press_what_was_told_as(NEW_TAB);
        assert!(asks_for_a_new_tab_alone(&world), "{opened}");
        world.tell_the_tabs(tabs(opened));
        world.holder.accept_the_last_with(opened);
        world.settle();
        assert_eq!(world.shown_tab(), Some(opened));
        world.forget();
        world.wait(MILLISECONDS_BETWEEN_TWO_PRESSES);
    }
}

#[test]
fn the_told_button_opens_a_tab_after_a_tab_was_closed() {
    let mut world = whose_tabs_were_told_just_now(tabs(3));
    changes_behind_what_was_told(&mut world, tabs(2));
    world.press_what_was_told_as(NEW_TAB);
    assert!(asks_for_a_new_tab_alone(&world));
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn the_told_row_shows_its_tab_after_another_was_opened_above_it() {
    let mut world = whose_tabs_were_told_just_now(tabs(3));
    changes_behind_what_was_told(&mut world, vec![tab(1), tab(4), tab(2), tab(3)]);
    world.press_what_was_told_as("탭 3");
    assert_eq!(world.shown_tab(), Some(3));
}

#[test]
fn the_told_row_shows_its_tab_after_another_was_closed_above_it() {
    let mut world = whose_tabs_were_told_just_now(tabs(4));
    changes_behind_what_was_told(&mut world, vec![tab(1), tab(3), tab(4)]);
    world.press_what_was_told_as("탭 3");
    assert_eq!(world.shown_tab(), Some(3));
}

#[test]
fn the_told_row_of_a_closed_tab_shows_no_other_tab() {
    let mut world = whose_tabs_were_told_just_now(tabs(4));
    changes_behind_what_was_told(&mut world, vec![tab(1), tab(3), tab(4)]);
    world.press_what_was_told_as("탭 2");
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(changes_asked_for(&world), Vec::<&TabChange>::new());
    assert_eq!(world.notice(), Some(NO_SUCH_TAB));
}

#[test]
fn a_press_after_the_new_elements_were_told_is_one_of_the_new_elements() {
    let mut world = whose_tabs_were_told_just_now(tabs(2));
    let before = world.told_number_of(NEW_TAB);
    changes_behind_what_was_told(&mut world, tabs(4));
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    assert_ne!(world.told_number_of(NEW_TAB), before);
    world.press_what_was_told_as(NEW_TAB);
    assert!(asks_for_a_new_tab_alone(&world));
}

fn asks_whether_to_close_the_shown_tab(world: &mut World) {
    world.press_and_let_go(command("w"));
    let needs_an_answer = Refusal::NeedsConfirmation(WouldStop::TheAgent);
    world.holder.refuse_the_last(needs_an_answer);
    world.settle();
    assert!(world.labels().contains(&CLOSE));
}

fn whose_question_went_and_another_opened() -> World {
    let mut world = whose_tabs_were_told_just_now(tabs(3));
    asks_whether_to_close_the_shown_tab(&mut world);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    world.tell_the_tabs(vec![tab(2), tab(3)]);
    assert_eq!(world.shown_tab(), Some(2));
    asks_whether_to_close_the_shown_tab(&mut world);
    world.forget();
    world
}

#[test]
fn the_button_of_a_question_that_went_answers_no_other_question() {
    let mut world = whose_question_went_and_another_opened();
    world.press_what_was_told_as(CLOSE);
    assert_eq!(changes_asked_for(&world), Vec::<&TabChange>::new());
    assert!(world.labels().contains(&CLOSE));
}

#[test]
fn the_button_of_the_next_question_answers_it_once_it_was_told() {
    let mut world = whose_question_went_and_another_opened();
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    world.press_what_was_told_as(CLOSE);
    assert!(matches!(
        changes_asked_for(&world)[..],
        [TabChange::Close { tab, is_confirmed: true }] if tab.0 == 2
    ));
    assert!(!world.labels().contains(&CLOSE));
}

fn pastes_a_line_that_would_run(world: &mut World) {
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text("ls\n".to_owned()));
    assert!(world.labels().contains(&PASTE));
}

#[test]
fn the_button_of_a_paste_that_went_sends_no_other_paste() {
    let mut world = whose_tabs_were_told_just_now(tabs(3));
    pastes_a_line_that_would_run(&mut world);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    world.tell_the_tabs(vec![tab(2), tab(3)]);
    pastes_a_line_that_would_run(&mut world);
    world.press_what_was_told_as(PASTE);
    assert_eq!(world.typed(20), "");
    assert!(world.labels().contains(&PASTE));
}

#[test]
fn a_row_beside_an_open_question_shows_no_tab() {
    let mut world = whose_tabs_were_told_just_now(tabs(3));
    asks_whether_to_close_the_shown_tab(&mut world);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    world.press_what_was_told_as("탭 3");
    assert_eq!(world.shown_tab(), Some(1));
    assert!(world.labels().contains(&CLOSE));
}

#[test]
fn two_presses_of_a_row_within_a_double_click_show_its_tab_and_edit_no_name() {
    let mut world = whose_tabs_were_told_just_now(tabs(3));
    for _ in 0..2 {
        world.press_what_was_told_as("탭 3");
        assert_eq!(world.shown_tab(), Some(3));
        assert!(!world.session.app.a_question_or_field_takes_the_keys);
        world.wait(MILLISECONDS_OF_A_DOUBLE_CLICK);
    }
}
