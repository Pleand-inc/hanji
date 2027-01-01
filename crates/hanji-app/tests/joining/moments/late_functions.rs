#![cfg(test)]

use hanji_configuration::pipe::order::{Act, Order};
use hanji_protocol::tabs::Tab;

use super::added::{
    PAUSE_OF_THE_PERSON, is_blocked, is_done, noted, open_the_drawer_that_was_asked_for,
    send_the_line, that_adds,
};
use crate::settings::shown::{are_open, press_the_key_of_the_settings, started_with};
use crate::world::{World, tab, tabs, with_a_drawer};

const TELLS_THE_REFUSAL: &str = "
(define (tell result)
  (begin
    (log-message
      (string-append \"ran \" (if (refused? result) (symbol->string (refusal-reason result)) \"it did\")))
    result))";
const OPENS_A_TAB_AND_GOES: &str = "
(add-hook :tab-blocked (lambda (id) (begin (open-tab) (tell (select-tab id)))))";
const A_LATE_ANSWER: u64 = 5_000;

fn that_opens_a_tab_and_goes() -> World {
    let functions = format!("{TELLS_THE_REFUSAL}\n{OPENS_A_TAB_AND_GOES}");
    let mut world = that_adds(&functions, tabs(2));
    is_blocked(&mut world, 2);
    world
}

fn open_the_third_tab(world: &mut World) {
    world.holder.take_the_tabs(tabs(3));
    world.holder.accept_the_last_with(3);
    world.settle();
}

#[test]
fn a_person_who_began_a_line_meanwhile_keeps_the_tab_and_the_program_gets_the_line() {
    let mut world = that_opens_a_tab_and_goes();
    world.wait(PAUSE_OF_THE_PERSON);
    world.type_text("fix");
    world.wait(A_LATE_ANSWER - PAUSE_OF_THE_PERSON);
    open_the_third_tab(&mut world);

    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.session.view().tabs.len(), 3);
    assert_eq!(noted(&world), ["person-busy"]);
    let log = world.log_of_the_configuration();
    assert!(log.contains("select-tab"), "{log}");
    assert_eq!(world.notice(), None);

    world.wait(20_000);
    world.type_text("bug");
    send_the_line(&mut world);
    world.wait(PAUSE_OF_THE_PERSON);
    assert_eq!(world.typed(10), "fixbug\r");
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn a_person_who_stays_away_finds_the_tab_after_the_answer() {
    let mut world = that_opens_a_tab_and_goes();
    world.wait(A_LATE_ANSWER);
    open_the_third_tab(&mut world);
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(noted(&world), ["it did"]);
}

#[test]
fn a_tab_that_opens_for_a_person_who_is_busy_comes_into_the_list_alone() {
    let opens = "(add-hook :tab-done (lambda (id) (open-tab)))";
    for (types, shown) in [("a", 1), ("", 3)] {
        let mut world = that_adds(opens, tabs(2));
        is_done(&mut world, 2);
        world.type_text(types);
        open_the_third_tab(&mut world);
        assert_eq!(world.shown_tab(), Some(shown));
        assert_eq!(world.session.view().tabs.len(), 3);
    }
}

#[test]
fn a_drawer_opens_for_a_person_who_types_and_the_keyboard_and_the_window_stay() {
    let functions = format!(
        "{TELLS_THE_REFUSAL}
(add-hook :tab-done
  (lambda (id) (begin (open-drawer id) (tell (focus :drawer)) (tell (close-window)))))"
    );
    let mut world = that_adds(&functions, tabs(1));
    is_done(&mut world, 1);
    world.wait(PAUSE_OF_THE_PERSON);
    world.type_text("a");
    open_the_drawer_that_was_asked_for(&mut world, tabs(1));
    world.type_text("b");

    assert_eq!(noted(&world), ["person-busy", "person-busy"]);
    assert_eq!(world.holder.typed_into(11), b"");
    assert_eq!(world.session.app.scene.terminals.len(), 2);
    assert!(!world.has_told(&Order::Act(Act::CloseTheWindow)));
}

#[test]
fn a_window_without_a_busy_person_is_closed() {
    let mut world = that_adds("(add-hook :tab-done (lambda (id) (close-window)))", tabs(1));
    is_done(&mut world, 1);
    assert!(world.has_told(&Order::Act(Act::CloseTheWindow)));
}

fn with_a_drawer_in_the_first() -> Vec<Tab> {
    vec![with_a_drawer(tab(1)), tab(2)]
}

#[test]
fn what_closes_the_terminal_that_the_person_types_into_is_refused() {
    for closes in ["(close-tab 1)", "(close-drawer 1)"] {
        let functions = format!(
            "{TELLS_THE_REFUSAL}
(add-hook :tab-done (lambda (id) (begin (name-tab 2 \"결제\") (tell {closes}))))"
        );
        let mut world = that_adds(&functions, with_a_drawer_in_the_first());
        let in_the_drawer = world.in_the_drawer(1, 1);
        world.click(1, (in_the_drawer, &[]));
        world.wait(PAUSE_OF_THE_PERSON);
        is_done(&mut world, 2);
        world.type_text("a");
        world.holder.accept_the_last();
        world.settle();
        assert_eq!(noted(&world), ["person-busy"]);
        assert_eq!(world.typed(11), "a");
    }
}

#[test]
fn what_closes_another_terminal_is_done_while_the_person_types() {
    for closes in ["(close-tab 2)", "(close-drawer 1)"] {
        let functions = format!(
            "{TELLS_THE_REFUSAL}
(add-hook :tab-done (lambda (id) (begin (name-tab 2 \"결제\") (tell {closes}))))"
        );
        let mut world = that_adds(&functions, with_a_drawer_in_the_first());
        is_done(&mut world, 2);
        world.type_text("a");
        world.holder.accept_the_last();
        world.settle();
        world.holder.accept_the_last();
        world.settle();
        assert_eq!(noted(&world), ["it did"]);
    }
}

#[test]
fn the_settings_that_a_person_opened_meanwhile_stay_open() {
    let init = format!(
        "{TELLS_THE_REFUSAL}
(add-hook :tab-done (lambda (id) (begin (name-tab 2 \"결제\") (tell (close-settings)))))"
    );
    let mut world = started_with(tabs(2), &[("init.scm", &init)]);
    is_done(&mut world, 2);
    press_the_key_of_the_settings(&mut world);
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(noted(&world), ["person-busy"]);
    assert!(are_open(&world));
}
