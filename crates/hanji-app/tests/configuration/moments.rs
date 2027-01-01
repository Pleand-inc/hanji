#![cfg(test)]

use hanji_lisp::{Failure, Kind};

use crate::drawing::drawn;
use crate::tools::checked;
use crate::world::{failure_of, works};

const ADDS_ONE: &str = "(add-hook :tab-done (lambda (id) id))\n";
const DIVIDES_BY_ZERO: &str = "(add-hook :tab-done (lambda (id) (quotient id 0)))";
const AN_EXAMPLE: &str = "(define-window-example \"창\" (table :appearance :light))";

fn kind_and_place(failure: &Failure) -> (Kind, String) {
    (failure.kind, failure.place.to_string())
}

#[test]
fn a_word_that_is_no_moment_is_an_error_that_names_the_three() {
    let failure = failure_of("\n(add-hook :tab-bloked (lambda (id) id))");
    assert_eq!(
        kind_and_place(&failure),
        (Kind::Value, "init.scm:2:11".to_owned())
    );
    for moment in [":tab-blocked", ":tab-done", ":tab-error"] {
        assert!(failure.to_string().contains(moment), "{failure}");
    }
}

#[test]
fn a_function_that_does_not_take_the_tab_alone_is_an_error_at_its_form() {
    for parameters in ["()", "(id name)"] {
        let failure = failure_of(&format!("\n(add-hook :tab-done (lambda {parameters} 1))"));
        assert_eq!(
            kind_and_place(&failure),
            (Kind::Arguments, "init.scm:2:1".to_owned())
        );
    }
}

#[test]
fn a_function_takes_the_tab_with_a_name_or_with_the_rest() {
    works("(define (tell id) id) (add-hook :tab-done tell)");
    works("(add-hook :tab-done (lambda ids ids))");
}

#[test]
fn a_configuration_adds_at_most_64_functions() {
    let most = ADDS_ONE.repeat(64);
    works(&most);
    let failure = failure_of(&format!("{most}{ADDS_ONE}"));
    assert_eq!(
        kind_and_place(&failure),
        (Kind::Value, "init.scm:65:1".to_owned())
    );
    assert!(failure.to_string().contains("64"), "{failure}");
}

#[test]
fn the_check_and_the_page_run_no_function_of_a_moment() {
    let with = format!("{AN_EXAMPLE}\n{DIVIDES_BY_ZERO}");
    let (output, text) = checked("a-moment-is-checked", &with);
    assert_eq!(output.status, 0, "{text}");
    assert_eq!(text, checked("no-moment-is-checked", AN_EXAMPLE).1);
    assert_eq!(
        drawn(("a-moment-is-drawn", &with), &["창"]),
        drawn(("no-moment-is-drawn", AN_EXAMPLE), &["창"])
    );
}
