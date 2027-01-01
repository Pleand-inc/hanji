#![cfg(test)]

use hanji_protocol::answer::Refusal;
use hanji_protocol::terminal::Status;

use super::added::{
    NOTES, NOTES_WHAT_IS_DONE, PAUSE_OF_THE_PERSON, is_blocked, is_done, noted,
    open_the_drawer_that_was_asked_for, send_the_line, that_adds, works,
};
use crate::attention::that_is;
use crate::configurations::{save, that_reads_again};
use crate::finding_commands::palette::{press_the_key_of_the_palette, runs};
use crate::pressed_keys::command;
use crate::settings::shown::started_with;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tabs};

const NOTHING: [&str; 0] = [];

fn answer_the_opening_of_a_tab(world: &mut World, number: u64) {
    world.holder.take_the_tabs(tabs(number));
    world.holder.accept_the_last_with(number);
    world.settle();
}

#[test]
fn the_functions_run_in_their_order_for_the_tab_that_asked_first() {
    let functions = r#"
(add-hook :tab-done (note "first"))
(add-hook :tab-error (note "error"))
(add-hook :tab-done (note "second"))"#;
    let mut world = that_adds(functions, tabs(3));
    world.type_text("a");
    is_done(&mut world, 3);
    world.report(10, that_is(Status::Error));
    send_the_line(&mut world);
    world.wait(PAUSE_OF_THE_PERSON);
    assert_eq!(noted(&world), ["first 3", "second 3", "error 1"]);
}

#[test]
fn the_functions_of_the_default_configuration_run_before_those_of_the_user() {
    let mut world = that_adds("(add-hook :tab-done (note \"default\"))", tabs(2));
    world.write_the_configuration_of_the_user(&format!(
        "{NOTES}\n(add-hook :tab-done (note \"user\"))"
    ));
    world.start_the_app_again();
    is_done(&mut world, 2);
    assert_eq!(noted(&world), ["default 2", "user 2"]);
}

#[test]
fn the_second_function_waits_for_the_answer_that_the_first_waits_for() {
    let functions = r#"
(add-hook :tab-done (lambda (id) (begin (open-tab) (log-message "ran first"))))
(add-hook :tab-done (lambda (id) (log-message "ran second")))"#;
    let mut world = that_adds(functions, tabs(2));
    is_done(&mut world, 2);
    world.wait(2_000);
    assert_eq!(noted(&world), NOTHING);
    answer_the_opening_of_a_tab(&mut world, 3);
    assert_eq!(noted(&world), ["first", "second"]);
}

#[test]
fn a_function_runs_after_a_command_that_waits() {
    let functions = format!(
        "{NOTES_WHAT_IS_DONE}
(define-command 'slow (lambda () (begin (open-tab) (log-message \"ran command\"))))
(bind-key \"cmd+e\" 'slow)"
    );
    let mut world = that_adds(&functions, tabs(2));
    world.press_and_let_go(command("e"));
    is_done(&mut world, 2);
    world.wait(2 * PAUSE_OF_THE_PERSON);
    assert_eq!(noted(&world), NOTHING);
    answer_the_opening_of_a_tab(&mut world, 3);
    assert_eq!(noted(&world), ["command", "done 2"]);
}

#[test]
fn a_function_runs_after_an_expression_that_waits() {
    let init = format!("{NOTES}\n{NOTES_WHAT_IS_DONE}");
    let mut world = started_with(tabs(2), &[("init.scm", &init)]);
    press_the_key_of_the_palette(&mut world);
    runs(
        &mut world,
        "(begin (open-tab) (log-message \"ran expression\"))",
    );
    world.change_the_window(|window| window.is_active = false);
    is_done(&mut world, 2);
    assert_eq!(noted(&world), NOTHING);
    answer_the_opening_of_a_tab(&mut world, 3);
    assert_eq!(noted(&world), ["expression", "done 2"]);
}

#[test]
fn a_function_that_does_not_end_is_ended_and_the_second_runs() {
    let functions = format!(
        "(define (on) (on))
(add-hook :tab-done (lambda (id) (on)))
{NOTES_WHAT_IS_DONE}"
    );
    let mut world = that_adds(&functions, tabs(2));
    is_done(&mut world, 2);
    assert_eq!(noted(&world), ["done 2"]);
    let log = world.log_of_the_configuration();
    assert!(log.contains("limit-steps"), "{log}");
}

#[test]
fn what_waits_for_many_tabs_keeps_no_command_from_running_and_all_of_it_runs() {
    let functions = format!(
        "{NOTES_WHAT_IS_DONE}\n{NOTES_WHAT_IS_DONE}\n{NOTES_WHAT_IS_DONE}
(define-command 'tell (lambda () (log-message \"ran command\")))
(bind-key \"cmd+e\" 'tell)"
    );
    let mut world = that_adds(&functions, tabs(30));
    world.type_text("a");
    for tab in 1..=30 {
        is_done(&mut world, tab);
    }
    world.press_and_let_go(command("e"));
    assert_eq!(noted(&world), ["command"]);
    assert_eq!(world.notice(), None);

    send_the_line(&mut world);
    world.wait(PAUSE_OF_THE_PERSON);
    let each_three_times = (1..=30).flat_map(|tab| vec![format!("done {tab}"); 3]);
    assert_eq!(noted(&world)[1..], each_three_times.collect::<Vec<_>>());
}

const FAILS_AFTER_THE_DRAWER: &str = r#"
(add-hook :tab-blocked
  (lambda (id)
    (begin
      (open-drawer id)
      (quotient id 0))))
(add-hook :tab-blocked (note "blocked"))"#;

#[test]
fn a_function_that_fails_ends_alone_and_runs_again_at_the_next_moment() {
    let mut world = that_reads_again(tabs(1));
    save(&mut world, &format!("{NOTES}{FAILS_AFTER_THE_DRAWER}"));
    world.wait(PAUSE_OF_THE_PERSON);
    world.forget();
    for count in 1..=2 {
        works(&mut world, 1);
        is_blocked(&mut world, 1);
        open_the_drawer_that_was_asked_for(&mut world, tabs(1));
        assert_eq!(world.session.app.scene.terminals.len(), 2);
        assert_eq!(
            world.notice(),
            Some(":tab-blocked 함수를 끝내지 못했어요. init.scm:8:7 계산할 수 없는 수예요")
        );
        let log = world.log_of_the_configuration();
        assert_eq!(log.matches(":tab-blocked: ").count(), count, "{log}");
        assert_eq!(noted(&world), vec!["blocked 1"; count]);
        world.wait(10_000);
    }
}

#[test]
fn what_stands_after_an_error_is_not_done() {
    let fails = "(add-hook :tab-blocked (lambda (id) (begin (quotient id 0) (open-drawer id))))";
    let mut world = that_adds(fails, tabs(1));
    is_blocked(&mut world, 1);
    assert!(world.notice().is_some());
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn a_refusal_that_is_not_the_result_shows_no_notice() {
    let goes_on = r#"(add-hook :tab-done
  (lambda (id) (begin (open-tab) (log-message "ran after"))))"#;
    let mut world = that_adds(goes_on, tabs(1));
    is_done(&mut world, 1);
    world.holder.refuse_the_last(Refusal::TooManyTabs);
    world.settle();
    assert_eq!(world.notice(), None);
    assert_eq!(noted(&world), ["after"]);
}

#[test]
fn a_connection_that_ends_before_the_answer_shows_no_notice_of_the_function() {
    let mut world = that_adds("(add-hook :tab-done (lambda (id) (open-tab)))", tabs(1));
    is_done(&mut world, 1);
    world.end_the_holder();
    let notice = world.notice().unwrap_or_default();
    assert!(!notice.contains("함수"), "{notice}");
}

#[test]
fn a_refusal_that_a_function_ends_with_is_shown_with_its_moment() {
    let mut world = that_adds("(add-hook :tab-done (lambda (id) (open-tab)))", tabs(1));
    is_done(&mut world, 1);
    world.holder.refuse_the_last(Refusal::TooManyTabs);
    world.settle();
    assert_eq!(
        world.notice(),
        Some(":tab-done 함수: 탭은 64개까지 열 수 있어요. 탭을 닫고 다시 시도해 주세요")
    );
}
