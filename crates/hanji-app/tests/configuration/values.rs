#![cfg(test)]

use hanji_app::configuration::tree::PlaceName;
use hanji_lisp::{Data, Kind};

use crate::world::{World, command_with, failure_of, is_true, works};

const HIDE: &str = "(define-command 'hide (lambda () (set-value! 'list-shown #f)))";
const OF_128_KIB: &str =
    "(fold (lambda (index text) (string-append text text)) \"0123456789abcdef\" (iota 13))";

#[test]
fn the_agent_list_is_hidden_by_a_value() {
    let mut world = World::with(HIDE);
    let lists = |world: &World| world.runtime.trees().window.count_of(PlaceName::AgentList);
    assert_eq!(lists(&world), 1);

    world.run("hide");

    assert_eq!(lists(&world), 0);
}

#[test]
fn a_value_begins_again_when_the_app_starts_again() {
    let mut world = World::with(HIDE);
    world.run("hide");
    assert!(!is_true(&world.value("list-shown")));

    let again = World::with(HIDE);

    assert!(is_true(&again.value("list-shown")));
}

#[test]
fn an_undeclared_name_fails_while_loading() {
    for call in ["(set-value! 'list-shwon #f)", "(value 'list-shwon)"] {
        let failure = failure_of(&format!("(define-command 'go\n(lambda () {call}))"));

        assert_eq!(failure.kind, Kind::Value, "{call}");
        assert_eq!(failure.place.line, 2);
        assert_eq!(failure.expected, "`list-shown`");
    }
}

#[test]
fn a_computed_name_that_is_undeclared_fails_when_the_call_runs() {
    for call in ["(value (car names))", "(set-value! (car names) #f)"] {
        let mut world = World::with(&format!(
            "(define names '(list-shwon)) {}",
            command_with(call)
        ));

        world.run("go");

        assert!(world.failure().contains(": value: "), "{}", world.failure());
    }
}

#[test]
fn each_kind_of_data_is_kept() {
    let world = World::after(
        "(set-value! 'seen
           (map (lambda (given) (set-value! 'list-shown given) (equal? given (value 'list-shown)))
                (list #t 3 1.5 \"가\" 'word (list #f 1 \"a\" 'b) (table :a 1 :b (list \"c\")))))",
    );

    assert_eq!(world.seen(), Data::List(vec![Data::Boolean(true); 7]));
}

fn assert_is_refused_with(given: &str, expected: &str) {
    let world = World::after(&format!("(set-value! 'seen {given})"));

    assert!(world.failure().contains(": value: "), "{}", world.failure());
    assert!(world.failure().contains(expected), "{}", world.failure());
    assert_eq!(world.seen(), Data::Boolean(false));
}

#[test]
fn a_function_is_not_kept() {
    for given in ["car", "(list 1 car)", "(table :a car)"] {
        assert_is_refused_with(given, "");
    }
}

#[test]
fn a_string_past_64_kib_is_not_kept() {
    assert_is_refused_with(OF_128_KIB, "64 KiB");
}

#[test]
fn a_list_and_a_first_value_past_64_kib_are_not_kept() {
    let of_1_kib = "a".repeat(1_024);
    assert_is_refused_with(
        &format!("(map (lambda (index) \"{of_1_kib}\") (iota 100))"),
        "64 KiB",
    );
    let failure = failure_of(&format!("(define-value 'long \"{}\")", of_1_kib.repeat(65)));

    assert_eq!(failure.kind, Kind::Value);
    assert!(failure.expected.contains("64 KiB"), "{failure}");
}

#[test]
fn a_configuration_declares_at_most_256_values() {
    let declared = |count: usize| {
        let values = (0..count).map(|number| format!("(define-value 'value-{number} 1)\n"));
        values.collect::<String>()
    };
    works(&declared(256));

    let failure = failure_of(&declared(257));

    assert_eq!((failure.kind, failure.place.line), (Kind::Value, 257));
    assert!(failure.expected.contains("256"), "{failure}");
}
