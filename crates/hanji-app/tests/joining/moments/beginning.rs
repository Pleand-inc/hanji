#![cfg(test)]

use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::{BlockedBy, State, Status, StatusRecord, Terminal};

use super::added::{
    GOES_TO_WHAT_IS_BLOCKED, NOTES, NOTES_WHAT_IS_DONE, PAUSE_OF_THE_PERSON, STAND_OF_A_LINE,
    is_blocked, is_done, noted, seen, that_adds, that_notes_what_is_done, works,
};
use crate::attention::{blocked_by, permission, that_is};
use crate::configurations::{save, that_reads_again};
use crate::elsewhere::world_with_others::{AT_WORK, WorldWithOthers};
use crate::holder_of_a_test::{HolderOfATest, terminal};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs};

const NOTES_EACH_MOMENT: &str = r#"
(add-hook :tab-blocked (note "blocked"))
(add-hook :tab-done (note "done"))
(add-hook :tab-error (note "error"))"#;
const NOTES_WHAT_IS_BLOCKED: &str = r#"(add-hook :tab-blocked (note "blocked"))"#;
const NOTHING: [&str; 0] = [];

fn blocked_terminal(number: u64) -> Terminal {
    Terminal {
        records: vec![permission()],
        ..terminal(number, State::Running)
    }
}

#[test]
fn each_moment_runs_its_function_with_the_number_of_the_tab() {
    let mut world = that_adds(NOTES_EACH_MOMENT, tabs(3));
    let asks = [
        that_is(Status::Blocked),
        blocked_by(BlockedBy::Permission),
        blocked_by(BlockedBy::Question),
        blocked_by(BlockedBy::Auth),
        that_is(Status::Done),
        that_is(Status::Error),
    ];
    for record in asks {
        works(&mut world, 2);
        world.report(20, record);
    }
    assert_eq!(
        noted(&world),
        [
            "blocked 2",
            "blocked 2",
            "blocked 2",
            "blocked 2",
            "done 2",
            "error 2"
        ]
    );
}

#[test]
fn a_function_that_is_added_twice_runs_twice() {
    let twice = format!("{NOTES_WHAT_IS_DONE}\n{NOTES_WHAT_IS_DONE}");
    let mut world = that_adds(&twice, tabs(2));
    is_done(&mut world, 2);
    assert_eq!(noted(&world), ["done 2", "done 2"]);
}

#[test]
fn a_tab_that_has_been_shown_for_a_minute_runs_its_function() {
    let mut world = that_adds(
        "(add-hook :tab-done (lambda (id) (open-drawer id)))",
        tabs(1),
    );
    world.wait(STAND_OF_A_LINE);
    world.tell_the_tabs(vec![seen(tab(1))]);
    is_done(&mut world, 1);
    assert!(matches!(
        changes(&world)[..],
        [TabChange::OpenDrawer { tab, .. }] if tab.0 == 1
    ));
}

#[test]
fn a_window_behind_another_app_goes_to_the_tab_and_the_tab_calls() {
    let mut world = that_adds(GOES_TO_WHAT_IS_BLOCKED, tabs(2));
    world.change_the_window(|window| window.is_active = false);
    is_blocked(&mut world, 2);
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.macos.texts(), [("탭 2", "허락 필요")]);
}

#[test]
fn a_function_runs_without_a_notification_when_they_are_off() {
    let mut world = that_reads_again(tabs(2));
    let off = "(set-options! :notifications #f)";
    save(&mut world, &format!("{NOTES}\n{NOTES_WHAT_IS_DONE}\n{off}"));
    world.wait(PAUSE_OF_THE_PERSON);
    is_done(&mut world, 2);
    assert_eq!(noted(&world), ["done 2"]);
    assert_eq!(world.macos.texts().len(), 0);
}

#[test]
fn another_kind_of_blocked_runs_the_function_again_and_another_message_does_not() {
    let mut world = that_adds(NOTES_WHAT_IS_BLOCKED, tabs(2));
    world.report(20, permission());
    world.report(20, blocked_by(BlockedBy::Question));
    assert_eq!(noted(&world), ["blocked 2", "blocked 2"]);

    world.report(
        20,
        StatusRecord {
            message: Some("다른 질문".to_owned()),
            count_at_the_last_report: 2,
            ..blocked_by(BlockedBy::Question)
        },
    );
    assert_eq!(noted(&world).len(), 2);
}

#[test]
fn what_asked_before_the_app_attached_runs_nothing() {
    let mut holder = HolderOfATest::with(tabs(3));
    holder.set_the_terminal(blocked_terminal(20));
    let functions = format!("{NOTES}\n{NOTES_WHAT_IS_BLOCKED}");
    let mut world = World::with(holder, &functions);
    world.wait(STAND_OF_A_LINE);
    assert_eq!(noted(&world), NOTHING);

    world.end_the_holder();
    world.holder.set_the_terminal(blocked_terminal(30));
    world.begin_the_holder();
    world.wait(PAUSE_OF_THE_PERSON);
    world.wait(PAUSE_OF_THE_PERSON);
    assert_eq!(noted(&world), NOTHING);

    works(&mut world, 3);
    is_blocked(&mut world, 3);
    assert_eq!(noted(&world), ["blocked 3"]);
}

#[test]
fn what_asked_before_a_configuration_came_into_force_runs_nothing() {
    let mut world = that_reads_again(tabs(2));
    is_blocked(&mut world, 2);
    save(&mut world, &format!("{NOTES}\n{NOTES_WHAT_IS_BLOCKED}"));
    world.wait(STAND_OF_A_LINE);
    assert_eq!(noted(&world), NOTHING);

    works(&mut world, 2);
    is_blocked(&mut world, 2);
    assert_eq!(noted(&world), ["blocked 2"]);
}

#[test]
fn what_waits_when_another_configuration_comes_into_force_runs_nothing() {
    let mut world = that_reads_again(tabs(2));
    save(&mut world, &format!("{NOTES}\n{NOTES_WHAT_IS_DONE}"));
    world.type_text("a");
    is_done(&mut world, 2);

    let other = r#"(add-hook :tab-done (note "other"))"#;
    save(&mut world, &format!("{NOTES}\n{other}"));
    world.wait(STAND_OF_A_LINE);
    world.wait(STAND_OF_A_LINE);

    assert_eq!(noted(&world), NOTHING);
    assert_eq!(world.notice(), None);
}

fn that_notes_what_is_blocked_at_each_computer() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let functions =
        format!("{NOTES}\n{NOTES_WHAT_IS_BLOCKED}\n(set-options! :relay \"relay.example.org\")");
    others.world.write_the_configuration_of_the_user(&functions);
    others.start_the_app_again();
    others
}

#[test]
fn what_asked_or_waited_before_the_window_changed_to_another_computer_runs_nothing() {
    let mut others = that_notes_what_is_blocked_at_each_computer();
    let at_work = &mut others.computer_mut(AT_WORK).holder;
    at_work.set_the_terminal(blocked_terminal(20));
    others.world.type_text("a");
    is_blocked(&mut others.world, 2);

    others.attach_to(AT_WORK);
    others.steps(5);
    others.world.wait(STAND_OF_A_LINE);
    others.world.wait(STAND_OF_A_LINE);
    assert_eq!(noted(&others.world), NOTHING);
}

#[test]
fn a_tab_of_the_shown_computer_runs_the_function() {
    let mut others = that_notes_what_is_blocked_at_each_computer();
    others.attach_to(AT_WORK);
    others.world.wait(STAND_OF_A_LINE);
    let at_work = &mut others.computer_mut(AT_WORK).holder;
    at_work.set_the_terminal(blocked_terminal(20));
    others.wait_until("the function", |others| {
        noted(&others.world) == ["blocked 2"]
    });
}

#[test]
fn a_function_runs_for_a_tab_that_was_opened_after_the_app_attached() {
    let mut world = that_notes_what_is_done(1);
    world.tell_the_tabs(vec![tab(1), tab(2)]);
    is_done(&mut world, 2);
    assert_eq!(noted(&world), ["done 2"]);
    assert_eq!(changes(&world), NO_CHANGE);
}
