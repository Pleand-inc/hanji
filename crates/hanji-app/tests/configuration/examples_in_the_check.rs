#![cfg(test)]

use hanji_configuration::names::PartName;
use hanji_configuration::tree::PlaceName;

use crate::evaluations::call_of;
use crate::examples::example_with;
use crate::names::names_of_the_app_and_where_they_are_allowed;
use crate::tools::checked;
use crate::world::{part_with, window_with};

const FAILS: &str = "(car '())";
const WINDOW: &str = "(column (agent-terminal :grow 1) (drawer))";
const WINDOW_EXAMPLE: &str = "(define-window-example \"창\" (table :device \"예시\"))";

fn errors_of(name: &str, init: &str) -> Vec<String> {
    let (output, text) = checked(name, init);
    let errors = text.lines().filter(|line| line.starts_with("init.scm:"));
    let errors: Vec<String> = errors.map(str::to_owned).collect();
    assert_eq!(output.status, u8::from(!errors.is_empty()), "{text}");
    errors
}

fn window_that_fails_when(condition: &str) -> String {
    let window = window_with(&format!("(if {condition} {FAILS} {WINDOW})"));
    format!("{window}\n{WINDOW_EXAMPLE}")
}

#[test]
fn an_example_that_fails_in_the_dark_appearance_alone_is_found() {
    let init = example_with(
        "(text :color (get (if (eq? appearance ':dark) (table) (table :edge \"#000000\")) :edge)
               \"a\")",
    );

    let errors = errors_of("example-dark", &init);

    let [error] = &errors[..] else {
        panic!("{errors:?}");
    };
    let ending = "in the example `줄` in the dark appearance";
    assert!(error.ends_with(ending), "{error}");
}

#[test]
fn an_example_that_fails_in_both_appearances_is_told_once() {
    let errors = errors_of("example-both", &example_with(FAILS));

    let [error] = &errors[..] else {
        panic!("{errors:?}");
    };
    let ending = "in the example `줄` in the light appearance";
    assert!(error.ends_with(ending), "{error}");
}

#[test]
fn a_window_example_is_built_in_the_appearance_that_its_view_does_not_give_too() {
    let init = window_that_fails_when(
        "(and (string=? (get view :device) \"예시\") (eq? (get view :appearance) ':dark))",
    );

    let errors = errors_of("example-window-dark", &init);

    let [error] = &errors[..] else {
        panic!("{errors:?}");
    };
    let ending = "in the example `창` in the dark appearance";
    assert!(error.ends_with(ending), "{error}");
}

#[test]
fn a_window_example_whose_part_fails_is_found() {
    let init = window_that_fails_when("(string=? (get view :device) \"예시\")");

    let errors = errors_of("example-window", &init);

    let [error] = &errors[..] else {
        panic!("{errors:?}");
    };
    assert!(error.contains("in the example `창`"), "{error}");
}

#[test]
fn the_errors_of_the_examples_stand_after_those_of_the_parts() {
    let first = example_with(FAILS);
    let second = first.replace('줄', "단추");
    let part = part_with(FAILS);

    let errors = errors_of("example-order", &format!("{first}\n{second}\n{part}"));

    let [of_the_part, of_the_first, of_the_second] = &errors[..] else {
        panic!("{errors:?}");
    };
    assert!(of_the_part.starts_with("init.scm:3:"), "{of_the_part}");
    assert!(of_the_first.contains("`줄`"), "{of_the_first}");
    assert!(of_the_second.contains("`단추`"), "{of_the_second}");
}

#[test]
fn an_example_that_gives_no_node_is_found() {
    for (name, value) in [
        ("example-string", "\"줄\""),
        ("example-list", "(list (row) (row))"),
    ] {
        let (output, text) = checked(name, &example_with(value));

        for part in [": type: ", "a node", "`줄`"] {
            assert!(text.contains(part), "{value}: {text}");
        }
        assert_eq!(output.status, 1, "{value}");
    }
}

#[test]
fn an_example_over_a_limit_of_a_tree_is_found() {
    let most_nodes = |rows: usize| {
        format!("(let ((one (row))) (column (map (lambda (place) one) (iota {rows}))))")
    };
    let longest = |letters: usize| format!("(text \"{}\")", "a".repeat(letters));
    for (name, over, within, limit) in [
        (
            "example-nodes",
            most_nodes(10_000),
            most_nodes(9_999),
            "10,000",
        ),
        (
            "example-string-length",
            longest(4_097),
            longest(4_096),
            "4 KiB",
        ),
    ] {
        let (output, text) = checked(name, &example_with(&over));

        for part in [": value: ", limit, "`줄`"] {
            assert!(text.contains(part), "{limit} is not told");
        }
        assert_eq!(output.status, 1, "{limit}");
        assert_eq!(
            errors_of(name, &example_with(&within)),
            Vec::<String>::new()
        );
    }
}

#[test]
fn the_check_calls_the_function_of_an_example() {
    let init = example_with("(begin (log-message \"예시\") (row))");

    let (output, _) = checked("example-message", &init);

    assert!(output.errors.contains("예시"), "{}", output.errors);
    assert_eq!(output.status, 0);
}

#[test]
fn an_example_of_a_node_that_calls_a_place_is_found() {
    let places = PlaceName::ALL.into_iter();
    let places = places.filter(|place| place.stands_in() == PartName::Window);
    let places: Vec<&str> = places.map(PlaceName::word).collect();
    let examples = places.iter();
    let examples: Vec<String> = examples
        .map(|place| example_with(&format!("({place})")).replace('줄', place))
        .collect();

    let errors = errors_of("example-places", &examples.join("\n"));

    assert_eq!(errors.len(), places.len(), "{errors:?}");
    for (error, place) in errors.iter().zip(places) {
        for part in [
            format!(": not-allowed-here: `{place}` is called in the part `:window`"),
            format!("in the example `{place}`"),
        ] {
            assert!(error.contains(&part), "{error}");
        }
    }
}

#[test]
fn the_function_of_an_example_calls_what_a_part_may_but_a_place_and_nothing_else() {
    let names = names_of_the_app_and_where_they_are_allowed().into_iter();
    let is_a_place = |name: &str| PlaceName::ALL.map(PlaceName::word).contains(&name);
    for (name, [_, is_allowed, _]) in names.filter(|(name, _)| !is_a_place(name)) {
        let call = call_of(name);
        let example = example_with(&format!("(let ((made {call}) (sum (+ 1 2))) (row))"));
        let init = format!("(define-value 'seen #f) {example}");
        let folder = name.replace('!', "");

        let (output, text) = checked(&format!("example-{folder}"), &init);

        let is_refused = text.contains(": not-allowed-here: ");
        assert_eq!(is_refused, !is_allowed, "{name}: {text}");
        assert_eq!(output.status, u8::from(!is_allowed), "{name}: {text}");
        let fails_as_the_example_is_built = text.contains("in the example `");
        let is_refused_at_building = !is_allowed && name != "load";
        assert_eq!(
            fails_as_the_example_is_built, is_refused_at_building,
            "{name}: {text}"
        );
    }
}
