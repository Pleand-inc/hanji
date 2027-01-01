#![cfg(test)]

use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::Status;

use super::shown::{
    CHOSEN_HOME, OTHER, SENTENCE, TAKE, TITLE, reads_the_files_again, stands, started,
    started_with, that_asks, without_a_chosen_folder,
};
use crate::as_shipped::click_the_button;
use crate::attention::that_is;
use crate::failed_starts::folders_of_the_openings;
use crate::settings::shown::write_a_file;
use crate::starting::{started as started_agents, that_are_off};
use crate::world::tabs;

const NONE: [&str; 0] = [];
const A_MINUTE: u64 = 60_000;
const IN_WORK: &str = "(set-options! :new-tab-folder \"~/work\")";
const AT_ONCE: &str = "(set-options! :start-agents :at-once)";

#[test]
fn a_computer_on_which_hanji_was_never_started_shows_the_question_alone() {
    let mut world = that_asks(0);
    world.wait(A_MINUTE);
    let [first, second] = TITLE;
    assert_eq!(
        world.labels(),
        [first, second, SENTENCE, CHOSEN_HOME, OTHER, TAKE]
    );
    assert_eq!(folders_of_the_openings(&world), NONE);
}

#[test]
fn the_question_stands_over_the_tabs_from_before() {
    let world = that_asks(2);
    assert!(!world.labels().contains(&"탭 1"));
    assert_eq!(world.session.app.scene.terminals.len(), 0);
}

#[test]
fn a_folder_that_any_file_sets_is_not_asked_for() {
    for file in [
        ("settings.scm", IN_WORK),
        ("init.scm", IN_WORK),
        ("hanjirc", "set new-tab-folder ~/work"),
    ] {
        let world = started_with(Vec::new(), &[file]);
        assert!(!stands(&world), "{file:?}");
        assert_eq!(folders_of_the_openings(&world), ["~/work"], "{file:?}");
    }
}

#[test]
fn files_that_set_something_else_leave_the_question() {
    let files = [
        ("init.scm", "(set-options! :font-size 15)"),
        ("settings.scm", "(set-options! :opacity 0.9)"),
    ];
    let world = started_with(Vec::new(), &files);
    assert!(stands(&world));
    assert_eq!(world.notice(), None);
}

#[test]
fn a_file_that_sets_the_folder_answers_the_question() {
    let mut world = that_asks(0);
    write_a_file(&world, ("init.scm", IN_WORK));
    reads_the_files_again(&mut world);
    assert!(!stands(&world));
    assert_eq!(folders_of_the_openings(&world), ["~/work"]);
}

#[test]
fn agents_that_start_at_once_wait_for_the_answer() {
    let holder = that_are_off(2);
    let files = [("init.scm", AT_ONCE)];
    let mut world = started(without_a_chosen_folder(holder, &files));
    world.wait(A_MINUTE);
    assert_eq!(started_agents(&world), []);

    click_the_button(&mut world, TAKE);
    world.settle();
    assert_eq!(started_agents(&world), [10, 20].map(TerminalNumber));
}

#[test]
fn an_agent_that_runs_under_the_question_calls_when_it_is_done() {
    let mut world = started_with(tabs(1), &[]);
    assert!(stands(&world));
    world.report(10, that_is(Status::Working));
    world.report(10, that_is(Status::Done));
    assert_eq!(world.macos.texts(), [("탭 1", "완료")]);
}
