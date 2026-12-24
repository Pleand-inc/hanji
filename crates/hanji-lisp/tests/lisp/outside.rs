use hanji_lisp::{Data, Kind};

use crate::host::{App, KIBIBYTE, check_values, ending_of, with_command};

const NESTS: &str = "(define (nested n) (fold (lambda (index value) (list value)) 1 (iota n)))";

fn with_a_value(body: &str) -> App {
    with_command(&format!("{NESTS} (define-value 'kept #f)"), body)
}

#[test]
fn a_value_that_nests_64_deep_is_kept_and_a_deeper_one_is_not() {
    let mut app = with_a_value("(set-value! 'kept (nested 64))");
    let mut past = with_a_value("(set-value! 'kept (nested 65))");

    assert_eq!(app.run("run").shown(), "#t");
    let failure = past.run("run").failure();
    assert_eq!(failure.kind, Kind::Value);
    assert!(failure.expected.contains("64 deep"), "{failure}");
    assert_eq!(past.host.values[0].1, Data::Boolean(false));
}

#[test]
fn a_value_of_20000_levels_is_made_and_is_not_kept() {
    let mut app = with_a_value("(set-value! 'kept (nested 20000))");

    assert_eq!(app.run("run").failure().kind, Kind::Value);
    assert_eq!(app.host.values[0].1, Data::Boolean(false));
}

#[test]
fn a_deep_argument_of_another_operation_is_an_error_without_a_request() {
    let mut app =
        with_a_value("(begin (set-value! 'kept (nested 64)) (open-tab :command (nested 65)))");

    let failure = app.run("run").failure();

    assert_eq!(failure.kind, Kind::Value);
    assert_eq!(app.host.asked.len(), 3);
}

#[test]
fn a_table_and_an_empty_list_count_as_a_level() {
    let mut app = with_a_value(
        "(let nest ((n 64) (value '())) (if (= n 0) (set-value! 'kept value) (nest (- n 1) (table :a value))))",
    );

    assert_eq!(app.run("run").failure().kind, Kind::Value);
}

#[test]
fn an_error_that_carries_a_deep_value_is_one_of_the_kind_value() {
    for call in ["(error \"deep\" (nested 65))", "(raise (nested 65))"] {
        let mut app = App::of(&format!(
            "{NESTS}\n(define-command 'run\n  (lambda () {call}))"
        ));

        let failure = app.run("run").failure();

        assert_eq!(failure.kind, Kind::Value, "{call}");
        assert_eq!(failure.place.to_string(), "init.scm:3:14", "{call}");
        assert!(failure.message.contains("64 lists"), "{call}: {failure}");
    }
}

#[test]
fn an_error_carries_a_value_that_nests_64_deep() {
    for call in ["(error \"deep\" (nested 64))", "(raise (nested 64))"] {
        let mut app = with_command(NESTS, call);

        assert_eq!(app.run("run").failure().kind, Kind::Raised, "{call}");
    }
}

#[test]
fn an_error_that_carries_a_large_value_gives_the_limit_and_not_the_value() {
    let doubled = "(let grow ((text \"0123456789abcdef\") (left 18)) (if (= left 0) text (grow (string-append text text) (- left 1))))";
    for call in [
        format!("(error {doubled})"),
        format!("(error \"a\" {doubled})"),
        "(raise (iota 100000))".to_owned(),
    ] {
        let failure = ending_of(&call).failure();

        assert_eq!(failure.kind, Kind::Value, "{call}");
        assert!(failure.message.contains("64 KiB"), "{call}: {failure}");
        assert!(failure.to_string().len() < 400, "{call}");
    }
}

#[test]
fn what_an_error_carries_holds_64_kibibytes_together() {
    let text = |bytes: usize| format!("\"{}\"", "a".repeat(bytes));
    let at_the_limit = format!(
        "(error {} {})",
        text(32 * KIBIBYTE),
        text(32 * KIBIBYTE - 2)
    );
    let past = format!(
        "(error {} {})",
        text(32 * KIBIBYTE),
        text(32 * KIBIBYTE - 1)
    );

    assert_eq!(ending_of(&at_the_limit).failure().kind, Kind::Raised);
    assert_eq!(ending_of(&past).failure().kind, Kind::Value);
}

#[test]
fn a_large_error_that_is_handled_is_a_value_like_another() {
    check_values(&[(
        "(guard (e (#t (length (car (error-object-irritants e))))) (error \"a\" (iota 100000)))",
        "100000",
    )]);
}

#[test]
fn deep_values_are_compared() {
    let mut app = with_command(NESTS, "(equal? (nested 20000) (nested 20000))");
    let mut other = with_command(NESTS, "(equal? (nested 20000) (nested 20001))");

    assert_eq!(app.run("run").shown(), "#t");
    assert_eq!(other.run("run").shown(), "#f");
}

#[test]
fn a_result_that_the_host_cannot_hold_is_given_as_its_description() {
    let mut app = with_command(NESTS, "(nested 20000)");

    let shown = app.run("run").shown();

    assert!(shown.starts_with("<the list ((((("), "{shown}");
    assert!(shown.len() < 100, "{shown}");
}

#[test]
fn each_kind_of_data_is_kept_and_read_back() {
    for value in [
        "#t",
        "12",
        "0.5",
        "\"a\"",
        "'a",
        "'(#t 1 \"a\" b (2))",
        "(table :a 1 :b '(\"c\") :d (table))",
        "'()",
    ] {
        let mut app = with_a_value(&format!(
            "(begin (set-value! 'kept {value}) (equal? (value 'kept) {value}))"
        ));

        assert_eq!(app.run("run").shown(), "#t", "{value}");
    }
}

#[test]
fn a_value_that_is_no_data_is_not_kept() {
    for value in [
        "car",
        "(lambda () 1)",
        "(list 1 car)",
        "(table :a (list car))",
        "'(a . b)",
        "(guard (e (#t e)) (car '()))",
    ] {
        let mut app = with_a_value(&format!("(set-value! 'kept {value})"));

        assert_eq!(app.run("run").failure().kind, Kind::Value, "{value}");
        assert_eq!(app.host.values[0].1, Data::Boolean(false), "{value}");
    }
}

#[test]
fn data_of_more_than_64_kibibytes_is_not_kept() {
    let long = "a".repeat(65 * KIBIBYTE);
    let kibibyte = "a".repeat(KIBIBYTE);
    for value in [
        format!("\"{long}\""),
        format!("(table :{long} 1)"),
        format!("(map (lambda (n) \"{kibibyte}\") (iota 100))"),
    ] {
        let failure = with_a_value(&format!("(set-value! 'kept {value})"))
            .run("run")
            .failure();

        assert_eq!(failure.kind, Kind::Value);
        assert!(failure.expected.contains("64 KiB"), "{failure}");
    }
}

#[test]
fn a_first_value_of_more_than_64_kibibytes_is_an_error_of_loading() {
    let text = format!("(define-value 'kept \"{}\")", "a".repeat(65 * KIBIBYTE));

    let failure = crate::host::failure_of(&text);

    assert_eq!(failure.kind, Kind::Value);
    assert!(failure.expected.contains("64 KiB"), "{failure}");
}

#[test]
fn a_text_of_64_kibibytes_is_kept() {
    let text = "a".repeat(64 * KIBIBYTE);

    let mut app = with_a_value(&format!("(set-value! 'kept \"{text}\")"));

    assert_eq!(app.run("run").shown(), "#t");
}
