use hanji_lisp::{Content, Failure, Kind, Reading};

use crate::host::{App, failure_of, failures_of, language};

fn read_with(contents: &[Content]) -> Vec<Failure> {
    let mut reading = Reading::starting_at(&language(), "init.scm");
    for content in contents {
        reading.give(content.clone());
    }
    reading.end().unwrap_err()
}

#[test]
fn a_file_is_evaluated_in_the_place_of_its_load() {
    let app = App::of_files(&[
        (
            "init.scm",
            "(log-message \"a\")\n(load \"b.scm\")\n(log-message (string-append name \"d\"))",
        ),
        ("b.scm", "(define name \"c\")\n(log-message \"b\")"),
    ]);

    assert_eq!(app.host.logged, ["\"a\"", "\"b\"", "\"cd\""]);
}

#[test]
fn a_file_in_a_folder_loads_by_the_path_from_the_folder_of_the_configuration() {
    let app = App::of_files(&[
        ("init.scm", "(load \"look/list.scm\")"),
        ("look/list.scm", "(load \"./look/colors.scm\")"),
        ("look/colors.scm", "(log-message \"colors\")"),
    ]);

    assert_eq!(app.host.logged, ["\"colors\""]);
    assert_eq!(
        app.configuration.files(),
        ["init.scm", "look/list.scm", "look/colors.scm"]
    );
}

#[test]
fn a_file_that_two_files_load_is_evaluated_once() {
    let app = App::of_files(&[
        ("init.scm", "(load \"keys.scm\") (load \"look.scm\")"),
        ("keys.scm", "(load \"colors.scm\") (log-message \"keys\")"),
        ("look.scm", "(load \"./colors.scm\") (log-message \"look\")"),
        ("colors.scm", "(log-message \"colors\")"),
    ]);

    assert_eq!(app.host.logged, ["\"colors\"", "\"keys\"", "\"look\""]);
}

#[test]
fn the_last_file_is_read_once_whether_or_not_the_first_loads_it() {
    for first in ["(define a 1)", "(load \"last.scm\") (load \"other.scm\")"] {
        let mut reading = Reading::starting_at(&language(), "init.scm").ending_with("last.scm");
        let mut wanted = Vec::new();
        while let Some(name) = reading.wanted().map(str::to_owned) {
            let text = if name == "init.scm" { first } else { "" };
            reading.give(Content::Bytes(text.as_bytes().to_vec()));
            wanted.push(name);
        }

        let count = wanted.iter().filter(|name| *name == "last.scm").count();
        assert_eq!((wanted[0].as_str(), count), ("init.scm", 1), "{first}");
        assert!(reading.end().is_ok(), "{first}");
    }
}

#[test]
fn several_last_files_are_read_in_their_order_after_what_the_first_loads() {
    let mut reading = Reading::starting_at(&language(), "init.scm")
        .ending_with("last.scm")
        .ending_with("after-it.scm");
    let mut wanted = Vec::new();

    while let Some(name) = reading.wanted().map(str::to_owned) {
        let text = match name.as_str() {
            "init.scm" => "(load \"other.scm\")",
            "other.scm" => "(define a 1)",
            "last.scm" => "(define b a)",
            _ => "(define c b)",
        };
        reading.give(Content::Bytes(text.as_bytes().to_vec()));
        wanted.push(name);
    }

    wanted.sort();
    assert_eq!(
        wanted,
        ["after-it.scm", "init.scm", "last.scm", "other.scm"]
    );
    assert!(reading.end().is_ok());
}

#[test]
fn a_load_inside_a_begin_at_the_top_is_at_the_top() {
    let app = App::of_files(&[
        (
            "init.scm",
            "(begin (load \"a.scm\") (define b 2)) (log-message a)",
        ),
        ("a.scm", "(define a \"a\")"),
    ]);

    assert_eq!(app.host.logged, ["\"a\""]);
}

#[test]
fn a_file_that_is_missing_is_an_error_at_its_load() {
    let failure = failure_of("\n  (load \"keys.scm\") (use-of-a-name-in-keys)");

    assert_eq!(failure.kind, Kind::File);
    assert_eq!(failure.place.to_string(), "init.scm:2:3");
    assert!(failure.message.contains("keys.scm"), "{failure}");
}

#[test]
fn a_name_that_a_file_which_is_not_read_may_define_is_no_error() {
    let failures = read_with(&[
        Content::Bytes(b"(load \"keys.scm\")\n(row-of 1)".to_vec()),
        Content::NotRead("permission denied".to_owned()),
    ]);

    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].kind, Kind::File);
    assert_eq!(failures[0].place.to_string(), "init.scm:1:1");
}

#[test]
fn a_first_file_that_is_not_read_is_an_error_that_names_it_and_the_cause() {
    let failures = read_with(&[Content::NotRead("permission denied".to_owned())]);

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::File);
    assert_eq!(failures[0].place.to_string(), "init.scm:1:1");
    assert!(failures[0].message.contains("init.scm"), "{}", failures[0]);
    assert!(
        failures[0].message.contains("permission denied"),
        "{}",
        failures[0]
    );
}

#[test]
fn a_load_in_another_place_than_the_top_is_not_allowed() {
    for (text, column) in [
        ("(define (more) (load \"keys.scm\"))", 16),
        ("(if #t (load \"keys.scm\"))", 8),
    ] {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::NotAllowedHere, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
    }
}

#[test]
fn files_that_load_each_other_give_the_circle_in_its_order() {
    let failures = failures_of(&[
        ("init.scm", "(load \"a.scm\")"),
        ("a.scm", "(load \"b.scm\")"),
        ("b.scm", "\n(load \"a.scm\")"),
    ]);

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::File);
    assert_eq!(failures[0].place.to_string(), "b.scm:2:1");
    assert!(
        failures[0]
            .message
            .contains("a.scm loads b.scm loads a.scm"),
        "{}",
        failures[0]
    );
}

#[test]
fn a_file_that_loads_itself_is_a_circle() {
    let failure = failure_of("(load \"init.scm\")");

    assert_eq!(failure.kind, Kind::File);
    assert!(
        failure.message.contains("init.scm loads init.scm"),
        "{failure}"
    );
}

#[test]
fn a_path_out_of_the_folder_is_an_error_at_the_path_and_is_not_asked_for() {
    for path in [
        "../other/init.scm",
        "/etc/init.scm",
        "a/../../b.scm",
        "",
        ".",
    ] {
        let mut reading = Reading::starting_at(&language(), "init.scm");
        reading.give(Content::Bytes(format!("(load \"{path}\")").into_bytes()));

        assert_eq!(reading.wanted(), None, "{path}");
        let failures = reading.end().unwrap_err();
        assert_eq!(failures.len(), 1, "{path}");
        assert_eq!(failures[0].kind, Kind::Value, "{path}");
        assert_eq!(failures[0].place.column, 7, "{path}");
    }
}

#[test]
fn a_load_takes_one_path_that_is_written_as_a_string() {
    for (text, kind) in [
        ("(load)", Kind::Arguments),
        ("(load \"a.scm\" \"b.scm\")", Kind::Arguments),
        ("(load 'keys)", Kind::Type),
        ("(load (string-append \"a\" \".scm\"))", Kind::Type),
    ] {
        assert_eq!(failure_of(text).kind, kind, "{text}");
    }
}

#[test]
fn an_empty_file_is_a_configuration() {
    let app = App::of("");

    assert_eq!(app.host.asked, Vec::<String>::new());
}
