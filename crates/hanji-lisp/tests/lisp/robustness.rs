#![cfg(test)]

use hanji_lisp::{Content, Failure, Kind, Reading, Reply, formatted};

use crate::drawing::Drawing;
use crate::host::{App, Host, language, load};

const ARGUMENTS: [&str; 28] = [
    "#t",
    "#f",
    "0",
    "-1",
    "1",
    "3",
    "9223372036854775807",
    "-9223372036854775808",
    "0.5",
    "-0.0",
    "\"\"",
    "\"한a\u{1F600}\"",
    "'a",
    ":a",
    "'()",
    "'(1 2 3)",
    "'(\"a\" \"b\")",
    "'((a 1) (b 2))",
    "'(1 . 2)",
    "(table)",
    "(table :a 1)",
    "(guard (e (#t e)) (car '()))",
    "(close-tab 1)",
    "car",
    "open-tab",
    "(lambda () 1)",
    "(lambda (a b) a)",
    "(lambda a a)",
];
const PIECES: [&str; 24] = [
    "(",
    "(",
    "(",
    ")",
    ")",
    ")",
    " ",
    "\n",
    "'",
    "`",
    ",",
    ",@",
    ".",
    "\"",
    "\\x3b;",
    ";",
    "#t",
    "define",
    "lambda",
    "let",
    "a",
    "1",
    "guard",
    "\u{1F600}",
];

fn failures_of_bytes(bytes: Vec<u8>) -> Vec<Failure> {
    let mut reading = Reading::starting_at(&language(), "init.scm");
    reading.give(Content::Bytes(bytes));
    match reading.end() {
        Err(failures) => failures,
        Ok(loading) => load(loading, Host::default())
            .ended
            .result
            .err()
            .into_iter()
            .collect(),
    }
}

fn failures_of_a_command(body: &str) -> Vec<Failure> {
    let text = format!("(define-command 'run (lambda () {body}))");
    let mut reading = Reading::starting_at(&language(), "init.scm");
    reading.give(Content::Bytes(text.into_bytes()));
    while reading.wanted().is_some() {
        reading.give(Content::Missing);
    }
    let loading = match reading.end() {
        Err(failures) => return failures,
        Ok(loading) => loading,
    };
    let loaded = load(loading, Host::default());
    let mut app = App {
        host: loaded.host,
        configuration: loaded.configuration.unwrap(),
    };
    app.host
        .replies
        .push_back(Reply::Refusal("no-such-tab".to_owned()));
    app.run("run").result.err().into_iter().collect()
}

fn check_that_none_is_internal(failures: &[Failure], text: &str) {
    for failure in failures {
        assert_ne!(failure.kind, Kind::Internal, "{text}: {failure}");
    }
}

#[test]
fn each_name_of_the_language_gives_a_result_or_an_error_for_any_arguments() {
    let mut drawing = Drawing::starting_at(2);
    for described in language().names() {
        for _time in 0..40 {
            let arguments: Vec<_> = (0..drawing.below(5))
                .map(|_index| drawing.one_of(&ARGUMENTS))
                .collect();
            let call = format!("({} {})", described.name, arguments.join(" "));

            check_that_none_is_internal(&failures_of_a_command(&call), &call);
        }
    }
}

#[test]
fn a_file_of_any_bytes_is_a_configuration_or_an_error() {
    let mut drawing = Drawing::starting_at(3);
    for _time in 0..500 {
        let bytes: Vec<u8> = (0..drawing.below(200))
            .map(|_index| u8::try_from(drawing.below(256)).unwrap())
            .collect();
        let shown = format!("{bytes:?}");

        check_that_none_is_internal(&failures_of_bytes(bytes), &shown);
    }
}

#[test]
fn a_file_of_any_order_of_the_notation_is_a_configuration_or_an_error() {
    let mut drawing = Drawing::starting_at(4);
    for _time in 0..5_000 {
        let text: String = (0..drawing.below(30))
            .map(|_index| drawing.one_of(&PIECES))
            .collect();

        check_that_none_is_internal(&failures_of_bytes(text.clone().into_bytes()), &text);
        if let Ok(once) = formatted("init.scm", &text) {
            assert_eq!(formatted("init.scm", &once).unwrap(), once, "{text}");
        }
    }
}

#[test]
fn bytes_that_are_no_text_are_an_error_of_reading() {
    let failures = failures_of_bytes(vec![b'(', 0xff, b')']);

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
}
