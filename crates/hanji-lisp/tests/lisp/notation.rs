use hanji_lisp::{Content, Kind, Reading};

use crate::host::{check_values, failure_of, language, with_command};

#[test]
fn a_file_holds_forms_in_the_notation_of_scheme_and_comments() {
    let mut app = with_command(
        "; the names\n(define names '(\"a\" \"b\")) ; (define names 1)",
        "names",
    );

    assert_eq!(app.run("run").shown(), "(\"a\" \"b\")");
}

#[test]
fn each_notation_is_read_as_the_value_that_r7rs_gives_it() {
    check_values(&[
        ("(cdr '(a . b))", "b"),
        ("'(a (b c) . (d))", "(a (b c) d)"),
        ("\"\\n\\t\\\\\\\"\\xD55C;\"", "\"\n\t\\\"한\""),
        ("-3", "-3"),
        ("+3", "3"),
        ("2.5", "2.5"),
        ("-.5", "-0.5"),
        ("1e3", "1000.0"),
        ("#t", "#t"),
        ("#f", "#f"),
        ("#true", "#t"),
        ("#false", "#f"),
        ("(let ((x 2) (y '(3 4))) `(1 ,x ,@y))", "(1 2 3 4)"),
        ("(quote a-b?)", "a-b?"),
        ("'...", "..."),
        ("'-", "-"),
    ]);
}

#[test]
fn a_name_may_hold_letters_outside_ascii() {
    let mut app = with_command("(define 목록 1)", "목록");

    assert_eq!(app.run("run").shown(), "1");
}

#[test]
fn notation_that_is_left_out_is_answered_with_what_is_written_in_its_place() {
    let rows = [
        ("[x 1]", "`[`", "`(`"),
        ("{x 1}", "`{`", "`(`"),
        ("#(1 2)", "`#(`", "`(list 1 2)`"),
        ("#\\a", "`#\\`", "a string of one character"),
        ("#| text |#", "`#|`", "`;`"),
        ("#;x", "`#;`", "`;`"),
        ("|x|", "`|`", "a symbol without `|`"),
        ("#x10", "`#x10`", "a decimal number"),
    ];
    for (text, found, instead) in rows {
        let failure = failure_of(&format!("  {text}"));

        assert_eq!(failure.kind, Kind::Read, "{text}");
        assert_eq!(failure.place.to_string(), "init.scm:1:3", "{text}");
        assert_eq!(failure.found, found, "{text}");
        assert!(failure.expected.contains(instead), "{text}: {failure}");
        assert!(failure.message.contains(found), "{text}: {failure}");
        assert!(failure.message.contains(instead), "{text}: {failure}");
    }
}

#[test]
fn a_closing_bracket_or_brace_is_answered_with_a_parenthesis() {
    for (text, found) in [("]", "`]`"), ("}", "`}`")] {
        let failure = failure_of(text);

        assert_eq!(failure.found, found);
        assert_eq!(failure.expected, "`)`");
    }
}

#[test]
fn an_escape_that_the_language_lacks_is_an_error_at_that_escape() {
    for text in ["\"ab\\q\"", "\"ab\\x41\"", "\"ab\\xD800;\"", "\"ab\\x;\""] {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::Read, "{text}");
        assert_eq!(failure.place.column, 4, "{text}");
    }
}

#[test]
fn a_string_that_is_not_closed_is_an_error_at_its_start() {
    let failure = failure_of("(list \"ab)");

    assert_eq!(failure.kind, Kind::Read);
    assert_eq!(failure.place.column, 7);
}

#[test]
fn a_dot_stands_before_the_last_part_of_a_pair_alone() {
    let rows = [
        ("'(. a)", 3),
        ("'(a . b c)", 9),
        ("'(a . b . c)", 9),
        ("'(a .)", 6),
        (". a", 1),
        ("'(' . a)", 5),
    ];
    for (text, column) in rows {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::Read, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
    }
}

#[test]
fn a_word_that_starts_as_a_number_and_is_none_is_an_error() {
    for text in ["1x", "-2-", ".5.5", "1e", "3/4"] {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::Read, "{text}");
        assert_eq!(failure.found, format!("`{text}`"));
    }
}

#[test]
fn a_file_that_is_no_utf_8_text_is_an_error_at_the_byte() {
    let mut reading = Reading::starting_at(&language(), "init.scm");
    reading.give(Content::Bytes(
        b"(define a 1)\n; \xEA\xB0\x80 \xFF".to_vec(),
    ));

    let failures = reading.end().unwrap_err();

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
    assert_eq!(failures[0].place.to_string(), "init.scm:2:5");
}

#[test]
fn a_symbol_with_a_colon_at_its_start_stands_for_itself() {
    check_values(&[("(list :width 40)", "(:width 40)"), ("(eq? :a ':a)", "#t")]);
}

#[test]
fn no_form_binds_a_symbol_with_a_colon_at_its_start() {
    let rows = [
        ("(define :width 40)", 9),
        ("(define (:width) 40)", 10),
        ("(lambda (:width) 1)", 10),
        ("(lambda (a . :width) 1)", 14),
        ("(lambda :width 1)", 9),
        ("(let ((:width 1)) 1)", 8),
        ("(let* ((:width 1)) 1)", 9),
        ("(letrec ((:width 1)) 1)", 11),
        ("(let :width ((a 1)) 1)", 6),
        ("(let loop ((:width 1)) 1)", 13),
        ("(guard (:width (#t 1)) 1)", 9),
        ("(lambda () (define :width 1) 1)", 20),
    ];
    for (text, column) in rows {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::Type, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
        assert!(failure.found.contains(":width"), "{text}: {failure}");
    }
}
