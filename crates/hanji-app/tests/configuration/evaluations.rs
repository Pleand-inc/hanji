#![cfg(test)]

use hanji_app::configuration::offers;
use hanji_app::configuration::runtime::Start;
use hanji_lisp::{Kind, Purpose};

use crate::names::names_of_the_app_and_where_they_are_allowed;
use crate::world::{
    DEFAULT, World, command_with, fault_of, key, order, part_with, read, three_tabs,
};

const WITHOUT_END: &str = "(let on ((n 0)) (on (+ n 1)))";

#[test]
fn a_command_that_runs_to_its_limit_gives_the_loop_its_turns() {
    let mut world = World::with_the_command(WITHOUT_END);
    world.runtime.run(order("go"));

    let mut turns = 0;
    while world.runtime.has_work() {
        world.advance();
        assert!(world.runtime.order_of(&key("cmd+t")).is_some());
        turns += 1;
    }

    assert!(turns >= 90, "{turns} turns");
    assert!(world.failure().contains("limit-steps"));
}

#[test]
fn a_loading_and_a_part_that_run_to_their_limits_give_the_loop_its_turns() {
    for (user, fewest) in [(WITHOUT_END.to_owned(), 90), (part_with(WITHOUT_END), 9)] {
        let mut world = World::with("");
        let saved = Some(read(&[("init.scm", &user)]));
        world.runtime.take_the_files(saved);

        let mut turns = 0;
        while world.runtime.has_work() {
            world.advance();
            assert_eq!(world.list()[0], "default list");
            turns += 1;
        }

        assert!(turns >= fewest, "{turns} turns");
        assert!(world.failure().contains("limit-steps"));
    }
}

#[test]
fn a_file_that_opens_a_tab_while_it_loads_fails_and_opens_none() {
    let world = started_with("(open-tab)");

    assert!(world.failure().contains("init.scm:1:1: not-allowed-here"));
    assert_eq!(world.requests(), []);
}

#[test]
fn a_part_changes_nothing() {
    for call in ["(set-value! 'list-shown #f)", "(close-tab 1)"] {
        assert_eq!(fault_of(call).kind, Kind::NotAllowedHere, "{call}");
    }
    let world = started_with("(define-part :window (lambda (view) (close-tab 1) (row)))");
    assert!(world.failure().contains("not-allowed-here"));
    assert_eq!(world.requests(), []);
}

#[test]
fn a_command_binds_no_key() {
    let world = World::after("(bind-key \"cmd+r\" 'go)");

    assert!(world.failure().contains("not-allowed-here"));
    assert!(!world.runtime.binds(&key("cmd+r")));
}

pub fn call_of(name: &str) -> String {
    match name {
        "set-value!" => "(set-value! 'seen 1)".to_owned(),
        "value" => "(value 'seen)".to_owned(),
        "load" => "(load \"keys.scm\")".to_owned(),
        _ => {
            let offers = offers::all();
            let offer = offers.iter().find(|offer| offer.name == name).unwrap();
            offer.example.clone()
        }
    }
}

fn started_with(user: &str) -> World {
    let start = Start::With {
        user: Some(read(&[("init.scm", user)])),
        copy: None,
    };
    World::started((DEFAULT, three_tabs()), start)
}

fn refusal_in(purpose: Purpose, call: &str) -> Option<String> {
    let declared = "(define-value 'seen #f)";
    let world = match purpose {
        Purpose::Loading => started_with(&format!("{declared} {call}")),
        Purpose::Building => started_with(&format!(
            "{declared} (define-part :window (lambda (state) (let ((made {call})) (row))))"
        )),
        Purpose::Running => {
            let mut world = started_with(&command_with(call));
            world.run("go");
            world
        }
    };
    let mut log = world.log().into_iter();
    log.find(|line| line.contains(": not-allowed-here: "))
}

const KINDS: [Purpose; 3] = [Purpose::Loading, Purpose::Building, Purpose::Running];
const WORDS_OF_THE_KINDS: [&str; 3] = [
    "while the files are loaded",
    "while a part is built",
    "while a command runs",
];

#[test]
fn each_function_is_refused_where_the_table_has_a_no() {
    for (name, allowed) in names_of_the_app_and_where_they_are_allowed() {
        for (kind, _) in KINDS.into_iter().zip(allowed).filter(|(_, yes)| !yes) {
            let refusal = refusal_in(kind, &call_of(name))
                .unwrap_or_else(|| panic!("{name} is let through in {kind:?}"));

            let where_it_is_called = refusal.split([';']).next().unwrap();
            let where_it_is_called = where_it_is_called.split(", not ").next().unwrap();
            let named = WORDS_OF_THE_KINDS.map(|words| where_it_is_called.contains(words));
            assert_eq!(named, allowed, "{name} in {kind:?}: {refusal}");
        }
    }
}

#[test]
fn each_function_is_let_through_where_the_table_has_a_yes() {
    for (name, allowed) in names_of_the_app_and_where_they_are_allowed() {
        for (kind, _) in KINDS.into_iter().zip(allowed).filter(|(_, yes)| *yes) {
            assert_eq!(refusal_in(kind, &call_of(name)), None, "{name} in {kind:?}");
        }
    }
    for kind in KINDS {
        assert_eq!(refusal_in(kind, "(+ 1 2)"), None, "{kind:?}");
    }
}

#[test]
fn a_file_holds_a_function_for_a_later_evaluation() {
    let mut world = World::with(&format!(
        "(define (opened) (open-tab)) {}",
        command_with("(opened)")
    ));

    world.run("go");

    assert_eq!(world.requests().len(), 1);
}

#[test]
fn the_log_is_written_from_each_kind_of_evaluation() {
    let mut world = World::with(
        "(log-message \"while loading\")
         (define-part :agent-list (lambda (view) (begin (log-message \"in a part\") (row))))
         (define-command 'go (lambda () (log-message \"in a command\")))",
    );
    world.run("go");

    for text in ["while loading", "in a part", "in a command"] {
        assert!(world.count_in_the_log(text) > 0, "{text}");
    }
}
