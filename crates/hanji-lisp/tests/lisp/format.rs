#![cfg(test)]

use hanji_lisp::{Kind, formatted};

use crate::drawing::Drawing;
use crate::host::value_of;

const FORMS_WITH_A_BODY: [&str; 10] = [
    "define", "lambda", "let", "let*", "letrec", "when", "unless", "begin", "guard", "case",
];
const ATOMS: [&str; 14] = [
    "a",
    "1",
    "-2.5",
    "\"a\\n\"",
    "\"x  \n   y\"",
    "#t",
    "'b",
    "`(a ,b ,@c)",
    ":gap",
    "define",
    "lambda",
    "let",
    "list",
    "()",
];
const SPACES: [&str; 7] = [
    " ",
    "  ",
    "\t",
    "\n",
    "   \n\n\n",
    " ;  a note  \n",
    "\n      ;; a (note\n",
];

fn check_formatted(rows: &[(&str, &str)]) {
    for (text, expected) in rows {
        assert_eq!(&formatted("init.scm", text).unwrap(), expected, "{text}");
    }
}

fn drawn_text(drawing: &mut Drawing, depth: usize) -> String {
    let mut text = String::new();
    for _item in 0..drawing.below(6) {
        if depth > 0 && drawing.below(3) == 0 {
            text.push('(');
            text.push_str(&drawn_text(drawing, depth - 1));
            text.push(')');
        } else {
            text.push_str(drawing.one_of(&ATOMS));
        }
        text.push_str(drawing.one_of(&SPACES));
    }
    text
}

fn without_spaces(text: &str) -> String {
    text.split_whitespace().collect()
}

#[test]
fn the_body_of_each_form_that_has_one_stands_two_spaces_in() {
    for name in FORMS_WITH_A_BODY {
        let text = format!("({name} x\ny)\n");

        let expected = format!("({name} x\n  y)\n");
        assert_eq!(formatted("init.scm", &text).unwrap(), expected);
    }
}

#[test]
fn an_argument_stands_below_the_first_one_or_one_space_in() {
    check_formatted(&[
        ("(list 1\n2\n3)\n", "(list 1\n      2\n      3)\n"),
        ("(list\n1\n2)\n", "(list\n 1\n 2)\n"),
        ("(cond (a 1)\n(b 2))\n", "(cond (a 1)\n      (b 2))\n"),
        ("((f 1) 2\n3)\n", "((f 1) 2\n 3)\n"),
        ("(f (g 1\n2)\n3)\n", "(f (g 1\n      2)\n   3)\n"),
        ("    (f 1)\n", "(f 1)\n"),
    ]);
}

#[test]
fn quoted_data_is_no_call() {
    check_formatted(&[
        ("'(define a\nb)\n", "'(define a\n  b)\n"),
        ("'(list (f a\nb))\n", "'(list (f a\n        b))\n"),
        ("`(a ,(list 1\n2))\n", "`(a ,(list 1\n           2))\n"),
        ("(list '\na)\n", "(list '\n       a)\n"),
    ]);
}

#[test]
fn the_spaces_between_two_forms_of_one_line_stay() {
    check_formatted(&[("(f  1   2)\n", "(f  1   2)\n")]);
}

#[test]
fn no_parenthesis_moves_to_another_line() {
    check_formatted(&[("(define (f)\n(g)\n)\n", "(define (f)\n  (g)\n  )\n")]);
}

#[test]
fn empty_lines_are_folded_and_spaces_at_the_end_are_removed() {
    check_formatted(&[
        ("(f)  \n\n\n\n(g)", "(f)\n\n(g)\n"),
        ("(f)\n\n(g)\n\n\n", "(f)\n\n(g)\n"),
        ("\n\n\n(f)\n", "\n(f)\n"),
        ("(f)\r\n(g)\r\n", "(f)\n(g)\n"),
        ("", ""),
        ("  \n", ""),
    ]);
}

#[test]
fn comments_stay_at_their_form() {
    check_formatted(&[
        (
            "(define (f)\n;; above  \n(g) ; at the end\n(h))\n",
            "(define (f)\n  ;; above\n  (g) ; at the end\n  (h))\n",
        ),
        ("    ; alone", "; alone\n"),
    ]);
}

#[test]
fn a_string_of_several_lines_keeps_its_text() {
    check_formatted(&[(
        "(list \"a  \n\n\n b\"\nc)\n",
        "(list \"a  \n\n\n b\"\n      c)\n",
    )]);
}

#[test]
fn a_formatted_text_reads_as_the_same_forms_and_is_formatted_already() {
    let mut drawing = Drawing::starting_at(1);
    for _time in 0..500 {
        let text = drawn_text(&mut drawing, 4);

        let once = formatted("init.scm", &text).unwrap();

        assert_eq!(formatted("init.scm", &once).unwrap(), once, "{text}");
        assert_eq!(without_spaces(&once), without_spaces(&text));
        assert_eq!(
            value_of(&format!("'({once}\n)")),
            value_of(&format!("'({text}\n)")),
            "{text}"
        );
    }
}

#[test]
fn a_text_that_cannot_be_read_gives_the_error_with_its_place() {
    let failure = formatted("keys.scm", "(define a 1)\n(define (f)\n  (g)").unwrap_err();

    assert_eq!(failure.kind, Kind::Read);
    assert!(
        failure.to_string().starts_with("keys.scm:2:1: read:"),
        "{failure}"
    );
}
