use hanji_lisp::Kind;

use crate::host::{check_values, failure_of, kind_of, value_of};

#[test]
fn a_division_gives_an_integer_when_it_leaves_no_rest() {
    check_values(&[
        ("(/ 6 3)", "2"),
        ("(/ 1 4)", "0.25"),
        ("(/ -9223372036854775808 2)", "-4611686018427387904"),
    ]);
}

#[test]
fn the_numbers_at_the_ends_of_the_range_are_kept() {
    check_values(&[
        ("9223372036854775807", "9223372036854775807"),
        ("-9223372036854775808", "-9223372036854775808"),
        ("(- 9223372036854775806 -1)", "9223372036854775807"),
        ("(* -4611686018427387904 2)", "-9223372036854775808"),
        ("(+ 4294967297 0.0)", "4294967297.0"),
        ("(+ -4294967297 0.0)", "-4294967297.0"),
        ("1.7976931348623157e308", "1.7976931348623157e308"),
    ]);
}

#[test]
fn a_result_that_no_number_holds_is_an_error_of_the_kind_number() {
    let rows = [
        "(+ 9223372036854775807 1)",
        "(- -9223372036854775808 1)",
        "(- -9223372036854775808)",
        "(* 9223372036854775807 2)",
        "(abs -9223372036854775808)",
        "(quotient -9223372036854775808 -1)",
        "(/ -9223372036854775808 -1)",
        "(+ 1e308 1e308)",
        "(- -1e308 1e308)",
        "(/ 1e308 0.1)",
        "(let loop ((n 10.0)) (loop (* n n)))",
    ];
    for body in rows {
        assert_eq!(kind_of(body), Kind::Number, "{body}");
    }
}

#[test]
fn a_division_by_zero_is_an_error_of_the_kind_number() {
    for body in [
        "(/ 1 0)",
        "(/ 1.0 0)",
        "(/ 1 0.0)",
        "(/ 0)",
        "(quotient 1 0)",
        "(remainder 1 0)",
        "(modulo 1 0)",
        "(modulo 1.0 0.0)",
    ] {
        assert_eq!(kind_of(body), Kind::Number, "{body}");
    }
}

#[test]
fn a_written_number_that_does_not_fit_is_an_error_at_that_number() {
    for number in [
        "9223372036854775808",
        "-9223372036854775809",
        "1e999",
        "+inf.0",
        "-nan.0",
    ] {
        let failure = failure_of(&format!("(list {number})"));

        assert_eq!(failure.kind, Kind::Number, "{number}");
        assert_eq!(failure.place.column, 7, "{number}");
        assert_eq!(failure.found, number);
    }
}

#[test]
fn a_text_of_a_number_that_does_not_fit_gives_false() {
    for number in ["9223372036854775808", "1e999", "+nan.0"] {
        let body = format!("(string->number \"{number}\")");

        assert_eq!(value_of(&body), "#f", "{number}");
    }
}
