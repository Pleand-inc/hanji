use hanji_lisp::{Failure, Kind};

use crate::host::{App, failure_of, failures_of};

fn callers_of(failure: &Failure) -> Vec<String> {
    failure
        .calls
        .iter()
        .map(|caller| format!("{} at {}", caller.name, caller.place))
        .collect()
}

#[test]
fn an_error_inside_a_called_function_gives_its_place_and_the_place_of_the_call() {
    let list = format!("{}(define (row-of tab)\n  (+ 1 tab))", "\n".repeat(10));
    let mut app = App::of_files(&[
        (
            "init.scm",
            "(load \"list.scm\")\n(define-command 'run (lambda () (list (row-of \"a\"))))",
        ),
        ("list.scm", &list),
    ]);

    let failure = app.run("run").failure();

    assert_eq!(failure.kind, Kind::Type);
    assert_eq!(failure.place.to_string(), "list.scm:12:3");
    assert_eq!((failure.place.end_line, failure.place.end_column), (12, 12));
    assert_eq!(failure.expected, "a number");
    assert_eq!(failure.found, "the string \"a\"");
    assert_eq!(callers_of(&failure), ["row-of at init.scm:2:39"]);
}

#[test]
fn an_error_that_the_configuration_made_gives_what_it_carries() {
    let mut app = App::of(
        "(define-command 'error (lambda () (error \"no tab\" 3 \"a\")))
(define-command 'raise (lambda () (raise 42)))",
    );

    let error = app.run("error").failure();
    let raise = app.run("raise").failure();

    assert_eq!(error.kind, Kind::Raised);
    assert_eq!(error.place.to_string(), "init.scm:1:35");
    assert_eq!(error.message, "no tab");
    assert_eq!(error.found, "3 \"a\"");
    assert_eq!(raise.kind, Kind::Raised);
    assert_eq!(raise.place.to_string(), "init.scm:2:35");
    assert_eq!(raise.found, "42");
}

#[test]
fn an_error_holds_the_8_innermost_calls() {
    let functions: Vec<_> = (1..20)
        .map(|index| format!("(define (f{index}) (list (f{})))\n", index + 1))
        .collect();
    let mut app = App::of(&format!(
        "{}(define (f20) (car '()))\n(define-command 'run f1)",
        functions.concat()
    ));

    let failure = app.run("run").failure();

    assert_eq!(failure.place.line, 20);
    let names: Vec<_> = failure.calls.iter().map(|call| call.name.clone()).collect();
    assert_eq!(
        names,
        ["f20", "f19", "f18", "f17", "f16", "f15", "f14", "f13"]
    );
    assert_eq!(failure.calls[0].place.line, 19);
    assert_eq!(failure.calls[7].place.line, 12);
}

#[test]
fn calls_inside_the_functions_that_walk_a_list_are_among_the_calls() {
    let mut app = App::of(
        "(define (row-of tab) (+ 1 tab))
(define (rows tabs) (map row-of tabs))
(define (sorted tabs) (sort tabs (lambda (a b) (row-of a))))
(define-command 'map (lambda () (list (rows '(1 \"a\")))))
(define-command 'sort (lambda () (list (sorted '(\"a\" \"b\")))))",
    );

    let map = app.run("map").failure();
    let sort = app.run("sort").failure();

    assert_eq!(
        callers_of(&map),
        ["row-of at init.scm:2:21", "rows at init.scm:4:39"]
    );
    assert_eq!(
        callers_of(&sort),
        ["row-of at init.scm:3:48", "sorted at init.scm:5:40"]
    );
}

#[test]
fn an_error_that_was_kept_while_loading_names_its_calls_in_a_command() {
    let mut app = App::of(
        "(define (first tabs) (car tabs))
(define kept (guard (e (#t e)) (list (first 1))))
(define-command 'run (lambda () (raise kept)))",
    );

    let failure = app.run("run").failure();

    assert_eq!(callers_of(&failure), ["first at init.scm:2:38"]);
}

#[test]
fn a_function_without_a_name_is_listed_as_a_lambda() {
    let mut app = App::of("(define-command 'run (lambda () (list ((lambda () (car '()))))))");

    let failure = app.run("run").failure();

    assert_eq!(callers_of(&failure), ["lambda at init.scm:1:39"]);
}

#[test]
fn a_column_counts_unicode_scalar_values() {
    let rows = [
        ("(list \"한지\" (opne-tab))", 13),
        ("(list \"\u{1F600}e\u{301}\" (opne-tab))", 14),
    ];
    for (text, column) in rows {
        let failure = failure_of(text);

        assert_eq!(failure.place.line, 1, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
        assert_eq!(failure.place.end_column, column + 8, "{text}");
    }
}

#[test]
fn a_failure_is_written_with_its_place_first() {
    let failure = failure_of("(define a)");

    assert_eq!(
        failure.to_string(),
        "init.scm:1:1: arguments: this form has another count of parts; expected at least 2 parts after the name; found 1"
    );
}

#[test]
fn a_failure_is_written_with_the_calls_that_led_there() {
    let mut app = App::of(
        "(define (first tabs) (car tabs)) (define-command 'run (lambda () (list (first 1))))",
    );

    let failure = app.run("run").failure();

    assert!(
        failure
            .to_string()
            .ends_with("found the integer 1; in first at init.scm:1:72"),
        "{failure}"
    );
}

#[test]
fn a_form_that_is_not_closed_gives_its_start_and_the_next_form() {
    let failures = failures_of(&[(
        "init.scm",
        "(define a 1)\n\n\n(define (f)\n  (list a\n    1)\n\n\n(define b 2)",
    )]);

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
    assert_eq!(failures[0].place.to_string(), "init.scm:4:1");
    assert!(failures[0].message.contains("line 4"), "{}", failures[0]);
    assert!(
        failures[0].message.contains("before line 9"),
        "{}",
        failures[0]
    );
}

#[test]
fn the_last_form_that_is_not_closed_gives_the_end_of_the_file() {
    let failure =
        failure_of("(define a 1)\n\n\n(define (f)\n  (list a\n    1)\n\n\n  (define b 2)");

    assert_eq!(failure.place.to_string(), "init.scm:4:1");
    assert!(failure.message.contains("line 4"), "{failure}");
    assert!(
        failure.message.contains("before the end of the file"),
        "{failure}"
    );
}

#[test]
fn a_parenthesis_that_closes_nothing_gives_its_place() {
    let failure = failure_of("(define a 1)\n(define b 2))");

    assert_eq!(failure.kind, Kind::Read);
    assert_eq!(failure.place.to_string(), "init.scm:2:13");
}

#[test]
fn a_quote_without_a_form_after_it_is_an_error() {
    let at_the_end = failure_of("(define a 1)\n'");
    let before_a_parenthesis = failure_of("(list ')");

    assert_eq!(at_the_end.kind, Kind::Read);
    assert_eq!(at_the_end.place.to_string(), "init.scm:2:1");
    assert_eq!(before_a_parenthesis.kind, Kind::Read);
    assert_eq!(before_a_parenthesis.place.column, 8);
}

#[test]
fn errors_of_reading_and_of_names_are_given_in_the_order_of_files_and_lines() {
    let failures = failures_of(&[
        (
            "init.scm",
            "(load \"keys.scm\")\n\n\n\n[x 1]\n\n\n\n(lambda () (unknown-at-9))",
        ),
        ("keys.scm", "\n(lambda () (unknown-at-2))"),
    ]);

    let places: Vec<_> = failures
        .iter()
        .map(|failure| format!("{} {}", failure.place, failure.kind))
        .collect();
    assert_eq!(
        places,
        [
            "init.scm:5:1 read",
            "init.scm:9:13 unknown-name",
            "keys.scm:2:13 unknown-name",
        ]
    );
}

#[test]
fn one_run_gives_the_error_of_each_function() {
    let failures = failures_of(&[(
        "init.scm",
        "(define (f) (one-unknown))\n(define (g) (two-unknown))",
    )]);

    let lines: Vec<_> = failures.iter().map(|failure| failure.place.line).collect();
    assert_eq!(lines, [1, 2]);
}

#[test]
fn one_run_gives_the_first_100_errors() {
    let functions: Vec<_> = (0..150)
        .map(|index| format!("(lambda () (unknown-{index}))\n"))
        .collect();

    let failures = failures_of(&[("init.scm", &functions.concat())]);

    let lines: Vec<_> = failures.iter().map(|failure| failure.place.line).collect();
    assert_eq!(lines, (1..=100).collect::<Vec<_>>());
}

#[test]
fn nothing_is_evaluated_when_a_name_is_unknown() {
    let failure = failure_of("(/ 1 0)\n(lambda () (frobnicate))");

    assert_eq!(failure.kind, Kind::UnknownName);
}

#[test]
fn a_definition_that_was_not_read_makes_no_unknown_name() {
    let failure = failure_of("(define (row-of tab) [tab])\n(define a (row-of 1))");

    assert_eq!(failure.kind, Kind::Read);
}
