#![cfg(test)]

use hanji_lisp::{Data, Evaluation, Kind, Purpose, Reply};

use crate::host::{Ended, with_command};

const MOST_BYTES: usize = 4_096;

fn written_end_of(body: &str) -> Ended {
    let mut app = with_command("", body);
    if body.contains("close-tab") {
        let refusal = Reply::Refusal("no-such-tab".to_owned());
        app.host.replies.push_back(refusal);
    }
    let evaluation = Evaluation::of(app.command("run"), Purpose::Running, Vec::new());
    app.end(evaluation.writing_its_value())
}

fn written(body: &str) -> String {
    let result = written_end_of(body).result.unwrap();
    let Data::Text(text) = result else {
        panic!("{body}: {result:?}");
    };
    text
}

#[test]
fn a_value_is_written_as_the_form_that_reads_as_it() {
    for (body, wanted) in [
        ("(+ 1 0.5)", "1.5"),
        ("(string-append \"결\" \"제\")", "\"결제\""),
        ("(list 1 'a \"b\")", "(1 a \"b\")"),
        ("(table :a #t)", "(table :a #t)"),
        ("(list)", "()"),
        ("#f", "#f"),
    ] {
        assert_eq!(written(body), wanted, "{body}");
    }
}

#[test]
fn a_function_which_no_command_can_give_as_data_is_written() {
    assert_eq!(written("car"), "car");
    assert_eq!(written("(lambda (a) a)"), "a function");
    assert_eq!(written("(list car 1)"), "(car 1)");
}

#[test]
fn a_refusal_stays_a_refusal_and_one_in_a_list_is_written() {
    let ended = written_end_of("(close-tab 99)");

    assert_eq!(ended.result, Ok(Data::Refusal("no-such-tab".to_owned())));

    let in_a_list = written("(list (close-tab 99))");
    assert_eq!(in_a_list, "(a refusal with the reason no-such-tab)");
}

#[test]
fn a_value_of_exactly_4_kib_is_written_whole_and_a_longer_one_is_cut() {
    let of_letters = |count: usize| format!("(string-append \"{}\")", "a".repeat(count));

    let whole = written(&of_letters(MOST_BYTES - 2));
    let cut = written(&of_letters(MOST_BYTES - 1));

    assert_eq!(whole, format!("\"{}\"", "a".repeat(MOST_BYTES - 2)));
    assert!(cut.ends_with('…'), "{}", &cut[cut.len() - 8..]);
    assert!(cut.len() <= MOST_BYTES + '…'.len_utf8(), "{}", cut.len());
}

#[test]
fn a_failure_is_one_as_without_the_writing() {
    let failure = written_end_of("(length 3)").failure();

    assert_eq!(failure.kind, Kind::Type);
}
