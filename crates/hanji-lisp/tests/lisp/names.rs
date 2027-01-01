use hanji_lisp::{Hint, Kind};

use crate::host::{App, failure_of, failures_of, language, load, read};

#[test]
fn a_misspelled_name_in_a_function_that_is_not_called_gives_the_nearest_name() {
    let failure = failure_of("(define (new) (opne-tab))");

    assert_eq!(failure.kind, Kind::UnknownName);
    assert_eq!(failure.place.to_string(), "init.scm:1:16");
    assert!(failure.message.contains("`open-tab`"), "{failure}");
    assert_eq!(failure.nearest.as_deref(), Some("open-tab"));
}

#[test]
fn the_nearest_name_may_be_one_of_the_file_or_of_the_text_around() {
    let of_the_file = failure_of("(define wide-row 1) (define (f) wide-rwo)");
    let around = failure_of("(define (f selected) (list selectde))");

    assert!(of_the_file.message.contains("`wide-row`"), "{of_the_file}");
    assert!(around.message.contains("`selected`"), "{around}");
}

#[test]
fn a_name_that_differs_by_three_letters_is_not_near() {
    let near = failure_of("(define wide-row 1) (define (f) wide-rowab)");
    let far = failure_of("(define wide-row 1) (define (f) wide-rowabc)");

    assert!(near.message.contains("`wide-row`"), "{near}");
    assert!(!far.message.contains("`wide-row`"), "{far}");
}

#[test]
fn a_name_that_is_near_no_other_gives_none() {
    let failure = failure_of("(frobnicate)");

    assert_eq!(failure.kind, Kind::UnknownName);
    assert_eq!(failure.place.column, 2);
    assert_eq!(failure.message, "no name `frobnicate` is known");
    assert_eq!(failure.nearest, None);
}

#[test]
fn an_unknown_name_in_a_later_file_stops_the_forms_before_it() {
    let failures = read(&[
        ("init.scm", "(log-message \"ran\")\n(load \"keys.scm\")"),
        ("keys.scm", "(define (f) (unknown-name))"),
    ])
    .unwrap_err();

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].place.to_string(), "keys.scm:1:14");
}

#[test]
fn a_function_uses_one_that_stands_later() {
    let mut app = App::of_files(&[
        (
            "init.scm",
            "(define (f) (list (g) (h)))\n(define (g) 1)\n(load \"later.scm\")\n(define-command 'run f)",
        ),
        ("later.scm", "(define (h) 2)"),
    ]);

    assert_eq!(app.run("run").shown(), "(1 2)");
}

#[test]
fn a_name_of_a_body_that_is_read_too_early_gives_the_place_of_its_binding() {
    let mut app = App::of(
        "(define (f) (define a b) (define b 1) a)
(define-command 'body f)
(define-command 'letrec (lambda () (letrec ((a b) (b 1)) a)))",
    );

    let body = app.run("body").failure();
    let letrec = app.run("letrec").failure();

    assert_eq!(body.kind, Kind::NotYetDefined);
    assert_eq!(body.place.to_string(), "init.scm:1:23");
    assert!(body.message.contains("init.scm:1:34"), "{body}");
    assert_eq!(letrec.kind, Kind::NotYetDefined);
    assert_eq!(letrec.place.to_string(), "init.scm:3:48");
    assert!(letrec.message.contains("init.scm:3:52"), "{letrec}");
}

#[test]
fn a_definition_that_is_read_before_it_ran_gives_its_place() {
    let failure = failure_of("(f)\n(define (f) 1)");

    assert_eq!(failure.kind, Kind::NotYetDefined);
    assert_eq!(failure.place.to_string(), "init.scm:1:2");
    assert!(failure.message.contains("init.scm:2:10"), "{failure}");
}

#[test]
fn a_name_of_another_lisp_is_answered_with_the_one_of_this() {
    let rows = [
        ("nil", ["#f", "'()"]),
        ("t", ["#t", "#t"]),
        ("defun", ["define", "define"]),
        ("defn", ["define", "define"]),
        ("defvar", ["define", "define"]),
        ("setq", ["define", "define"]),
        ("fn", ["lambda", "lambda"]),
        ("define-syntax", ["a function", "no macros"]),
        ("defmacro", ["a function", "no macros"]),
        ("let-syntax", ["a function", "no macros"]),
        ("do", ["`let`", "`for-each`"]),
        ("while", ["`let`", "`map`"]),
        ("dolist", ["`let`", "`map`"]),
        ("loop", ["`let`", "`map`"]),
        ("vector", ["`list`", "`table`"]),
        ("make-vector", ["`list`", "`table`"]),
        ("hash-map", ["`list`", "`table`"]),
        ("make-hash-table", ["`list`", "`table`"]),
        ("call/cc", ["`guard`", "`guard`"]),
        ("call-with-current-continuation", ["`guard`", "`guard`"]),
        ("dynamic-wind", ["`guard`", "`guard`"]),
        ("condition-case", ["`guard`", "`guard`"]),
        ("require", ["`load`", "`load`"]),
        ("import", ["`load`", "`load`"]),
        ("include", ["`load`", "`load`"]),
        ("display", ["`log-message`", "`string-append`"]),
        ("print", ["`log-message`", "`string-append`"]),
        ("format", ["`log-message`", "`string-append`"]),
        ("message", ["`log-message`", "`string-append`"]),
        ("eval", ["does not have", "does not have"]),
        ("string->symbol", ["does not have", "does not have"]),
        ("set!", ["`define-value`", "`set-value!`"]),
        ("set-car!", ["`define-value`", "`set-value!`"]),
        ("set-cdr!", ["`define-value`", "`set-value!`"]),
        ("string-set!", ["`define-value`", "`set-value!`"]),
        ("vector-set!", ["`define-value`", "`set-value!`"]),
    ];
    for (name, answers) in rows {
        let failure = failure_of(&format!("({name} 1 2)"));

        assert_eq!(failure.kind, Kind::UnknownName, "{name}");
        assert_eq!(failure.place.column, 2, "{name}");
        for answer in answers {
            assert!(failure.message.contains(answer), "{name}: {failure}");
        }
    }
}

#[test]
fn a_form_of_another_lisp_is_answered_at_its_name() {
    let failures = failures_of(&[("init.scm", "(defun twice (x) (* 2 x))")]);

    assert_eq!(failures[0].place.column, 2);
    assert!(failures[0].message.contains("`define`"), "{}", failures[0]);
}

#[test]
fn a_name_that_two_files_define_gives_both_places() {
    let failures = failures_of(&[
        ("init.scm", "(load \"keys.scm\")\n(define wide 1)"),
        ("keys.scm", "\n\n(define (wide) 2)"),
    ]);

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Duplicate);
    let text = failures[0].to_string();
    assert!(text.contains("init.scm:2:9"), "{text}");
    assert!(text.contains("keys.scm:3:10"), "{text}");
}

#[test]
fn a_name_that_one_file_defines_twice_gives_both_lines() {
    let failure = failure_of("(define wide 1)\n\n(define wide 2)");

    assert_eq!(failure.kind, Kind::Duplicate);
    assert_eq!(failure.place.to_string(), "init.scm:3:9");
    assert!(failure.message.contains("init.scm:1:9"), "{failure}");
}

#[test]
fn a_command_that_the_host_refuses_as_a_second_one_gives_both_places() {
    let failure = failure_of(
        "\n\n(define-command 'review (lambda () 1))\n\n\n\n\n\n(define-command 'review (lambda () 2))",
    );

    assert_eq!(failure.kind, Kind::Duplicate);
    assert_eq!(failure.place.to_string(), "init.scm:9:17");
    assert!(failure.message.contains("init.scm:3:17"), "{failure}");
}

#[test]
fn an_unknown_name_that_is_looked_up_gives_the_same_answer_as_loading() {
    let language = language();

    assert_eq!(
        language.hint_for("opne-tab"),
        Hint::Nearest("open-tab".to_owned())
    );
    assert_eq!(
        language.hint_for("defun"),
        Hint::InsteadOfAnotherLisp("`define`".to_owned())
    );
    assert_eq!(
        language.hint_for("eval"),
        Hint::ToldOfAnotherLisp(
            "the language does not have it and has nothing in its place".to_owned()
        )
    );
    assert_eq!(language.hint_for("frobnicate"), Hint::None);
}

#[test]
fn a_quoted_name_that_is_given_to_an_operation_is_known_after_loading() {
    let loaded = load(
        read(&[(
            "init.scm",
            "(define (f)\n  (list (value 'list-shwon) (value (car '(a))) (set-value! 'wide 1)))",
        )])
        .unwrap(),
        crate::host::Host::default(),
    );
    let configuration = loaded.configuration.unwrap();

    let quoted: Vec<_> = configuration
        .quoted_arguments()
        .into_iter()
        .map(|quoted| {
            let place = configuration.place_of(quoted.span);
            format!("{} {} {place}", quoted.function, quoted.symbol)
        })
        .collect();

    assert_eq!(quoted.len(), 2);
    assert!(
        quoted.contains(&"value list-shwon init.scm:2:16".to_owned()),
        "{quoted:?}"
    );
    assert!(
        quoted.contains(&"set-value! wide init.scm:2:60".to_owned()),
        "{quoted:?}"
    );
}
