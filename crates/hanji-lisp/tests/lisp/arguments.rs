#![cfg(test)]

use hanji_lisp::Kind;

use crate::host::{KIBIBYTE, ending_of, with_command};

fn check_counts(rows: &[(&str, &str, &str)]) {
    for (body, expected, found) in rows {
        let mut app = with_command("(define (one a) a) (define (from-one a . b) b)", body);
        let failure = app.run("run").failure();

        assert_eq!(failure.kind, Kind::Arguments, "{body}");
        assert_eq!(&failure.expected, expected, "{body}");
        assert_eq!(&failure.found, found, "{body}");
    }
}

#[test]
fn a_wrong_count_of_arguments_gives_the_count_expected_and_the_count_found() {
    check_counts(&[
        ("(one 1 2)", "1 arguments", "2 arguments"),
        ("(one)", "1 arguments", "0 arguments"),
        ("(from-one)", "at least 1 arguments", "0 arguments"),
        ("(car)", "1 arguments", "0 arguments"),
        ("(car '(1) '(2))", "1 arguments", "2 arguments"),
        ("(get (table))", "2 to 3 arguments", "1 arguments"),
        ("(= 1)", "at least 2 arguments", "1 arguments"),
        ("(select-tab)", "1 arguments", "0 arguments"),
        ("(select-tab 1 2)", "1 arguments", "2 arguments"),
        ("(scroll)", "1 to 2 arguments", "0 arguments"),
        ("(map one '(1) '(2))", "1 arguments", "2 arguments"),
        ("(apply one '(1 2))", "1 arguments", "2 arguments"),
        ("(sort '(1 2) one)", "1 arguments", "2 arguments"),
        ("(member 1 '(1) =)", "2 arguments", "3 arguments"),
        ("(assoc 1 '((1 2)) =)", "2 arguments", "3 arguments"),
        ("(string->number \"ff\" 16)", "1 arguments", "2 arguments"),
        ("(number->string 10 2)", "1 arguments", "2 arguments"),
    ]);
}

#[test]
fn a_name_without_a_value_in_a_table_is_an_error_of_the_kind_arguments() {
    assert_eq!(ending_of("(table :a)").failure().kind, Kind::Arguments);
}

#[test]
fn an_operation_that_gets_a_wrong_argument_is_not_asked() {
    let rows = [
        ("(select-tab)", Kind::Arguments),
        ("(open-tab :foldr \"~/work\")", Kind::Arguments),
        ("(open-tab :folder)", Kind::Arguments),
        ("(open-tab :folder \"a\" :folder \"b\")", Kind::Arguments),
        ("(open-tab \"~/work\")", Kind::Arguments),
        ("(set-font-size! 200)", Kind::Value),
        ("(set-font-size! 5)", Kind::Value),
        ("(set-font-size! 7.9)", Kind::Value),
        ("(set-font-size! \"14\")", Kind::Type),
        ("(move-tab 3 0)", Kind::Value),
        ("(move-tab 3 101)", Kind::Value),
        ("(move-tab 3 \"first\")", Kind::Type),
        ("(move-tab 3 1.5)", Kind::Type),
        ("(name-tab 1 'review)", Kind::Type),
        ("(open-tab :folder 1)", Kind::Type),
        ("(open-tab :command \"claude\")", Kind::Type),
        ("(open-tab :command '(1))", Kind::Type),
        ("(open-tab :command '(\"a\" . \"b\"))", Kind::Type),
        ("(value \"wide\")", Kind::Type),
        ("(scroll 1 2)", Kind::Type),
        (
            "(name-tab 1 (string-join (map (lambda (n) \"0123456789\") (iota 103)) \"\"))",
            Kind::Value,
        ),
    ];
    for (body, kind) in rows {
        let mut app = with_command("", body);
        let failure = app.run("run").failure();

        assert_eq!(failure.kind, kind, "{body}: {failure}");
        assert_eq!(app.host.asked.len(), 1, "{body}");
    }
}

#[test]
fn an_operation_takes_the_values_at_the_ends_of_its_range() {
    for body in [
        "(set-font-size! 8)",
        "(set-font-size! 32.0)",
        "(move-tab 1 1)",
        "(move-tab 1 100)",
        "(open-tab :folder #f :command #f)",
        "(open-tab :command '())",
        "(open-tab :command '(\"claude\" \"-c\"))",
        "(scroll (lambda () 1))",
        "(name-tab 1 (string-join (map (lambda (n) \"01234567\") (iota 128)) \"\"))",
    ] {
        assert!(ending_of(body).result.is_ok(), "{body}");
    }
}

#[test]
fn a_property_that_an_operation_lacks_is_answered_with_those_that_it_has() {
    let failure = ending_of("(open-tab :foldr \"~/work\")").failure();

    assert!(failure.found.contains(":foldr"), "{failure}");
    for name in [":folder", ":command", ":resume-command"] {
        assert!(failure.expected.contains(name), "{failure}");
    }
}

#[test]
fn a_long_name_that_an_operation_lacks_is_told_by_its_start() {
    let name = format!(":{}", "a".repeat(100 * KIBIBYTE));

    let failure = ending_of(&format!("(open-tab {name} 1)")).failure();

    assert_eq!(failure.kind, Kind::Arguments);
    assert_eq!(failure.found, format!("`:{}…`", "a".repeat(59)));
    assert!(failure.to_string().len() < KIBIBYTE);
}

#[test]
fn an_error_of_a_property_names_it() {
    let failure = ending_of("(open-tab :folder 1)").failure();

    assert!(
        failure.message.contains("the value of `:folder`"),
        "{failure}"
    );
    assert_eq!(failure.expected, "a string of at most 4 KiB or #f");
    assert_eq!(failure.found, "the integer 1");
}

#[test]
fn an_error_of_a_range_names_the_range() {
    let failure = ending_of("(set-font-size! 200)").failure();

    assert_eq!(failure.expected, "a number from 8 to 32");
    assert_eq!(failure.found, "the integer 200");
}

#[test]
fn a_property_after_another_argument_is_an_error() {
    let mut app = with_command(
        "(define-part :tab-bar (lambda (view) (text \"a\" :bold #t)))",
        "1",
    );

    let failure = app.build(":tab-bar").failure();

    assert_eq!(failure.kind, Kind::Arguments);
    assert!(failure.found.contains(":bold"), "{failure}");
}
