#![cfg(test)]

use crate::world::{Answer, World, part_with};

const BUILT: &str = "log-message: built";

fn world_that_counts(command: &str) -> World {
    let part = part_with(
        "(begin (log-message \"built\")
                (column (map (lambda (tab) (text (get tab :name))) (get view :tabs))))",
    );
    let mut world = World::with(&format!("{part} {command}"));
    world.forget();
    world
}

#[test]
fn output_that_changes_nothing_in_the_view_builds_nothing() {
    let mut world = world_that_counts("");

    for _ in 0..1_000 {
        world.change_the_view(|_| ());
    }

    assert!(!world.runtime.wants_a_frame());
    assert_eq!(world.count_in_the_log(BUILT), 0);
}

#[test]
fn a_part_is_built_once_for_all_changes_before_a_frame() {
    let mut world = world_that_counts("");
    for number in 0..1_000 {
        let mut view = world.runtime.view().clone();
        view.tabs[0].tab.name = format!("이름 {number}");
        world.runtime.set_the_view(view);
    }

    world.settle();

    assert_eq!(world.count_in_the_log(BUILT), 1);
    assert_eq!(world.list()[0], "이름 999");
}

fn world_with_a_checked_configuration_behind(command: &str) -> World {
    let others =
        format!("(define-value 'mine \"before\") (define-command 'go (lambda () {command}))");
    let mut world = World::with(&others);
    world.answers.push_back(Answer::Waits);
    world.run("go");
    let part = part_with(
        "(begin (log-message \"built\")
                (column (text (value 'mine))
                        (map (lambda (tab) (text (get tab :name))) (get view :tabs))))",
    );
    world.save(&format!("{part} {others}"));
    assert_eq!(world.count_in_the_log(BUILT), 1);
    world.forget();
    world
}

#[test]
fn a_checked_configuration_is_built_once_more_after_a_change_of_the_view() {
    let mut world = world_with_a_checked_configuration_behind("(name-tab 1 \"하나\")");
    world.change_the_view(|view| "결제".clone_into(&mut view.tabs[1].tab.name));

    world.accept_what_waits();

    assert_eq!(world.list(), ["before", "하나", "결제", "셋"]);
    assert_eq!(world.count_in_the_log(BUILT), 1);
}

#[test]
fn a_checked_configuration_is_built_once_more_after_a_change_of_a_value() {
    let command = "(begin (name-tab 1 \"하나\") (set-value! 'mine \"after\"))";
    let mut world = world_with_a_checked_configuration_behind(command);

    world.accept_what_waits();

    assert_eq!(world.list(), ["after", "하나", "둘", "셋"]);
    assert_eq!(world.count_in_the_log(BUILT), 1);
}

#[test]
fn a_part_is_built_once_after_a_value_and_once_after_a_configuration() {
    let command = "(define-value 'mine 1)
                   (define-command 'go (lambda () (set-value! 'mine 2)))";
    let mut world = world_that_counts(command);

    world.run("go");
    assert_eq!(world.count_in_the_log(BUILT), 1);
    world.forget();

    let part = part_with("(begin (log-message \"built\") (row))");
    world.save(&format!("{part} {command}"));
    assert_eq!(world.count_in_the_log(BUILT), 1);
}
