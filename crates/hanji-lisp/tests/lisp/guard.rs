use hanji_lisp::{Kind, Limits, Objection, Purpose, Reply};

use crate::host::{App, check_values, ending_of, with_command};

#[test]
fn a_clause_that_accepts_the_error_gives_the_value() {
    check_values(&[
        (
            "(guard (e (#t (error-object-message e))) (error \"no tab\" 3))",
            "\"no tab\"",
        ),
        ("(guard (e (#t 0)) (+ 1 2))", "3"),
        (
            "(guard (e (#t (error-object-irritants e))) (error \"no tab\" 3))",
            "(3)",
        ),
        ("(guard (e (#t e)) (raise 42))", "42"),
        (
            "(guard (e ((eq? (error-kind e) 'type) 'handled)) (car '()))",
            "handled",
        ),
        ("(guard (e (#f 1) (#t 2)) (raise 'a))", "2"),
        ("(+ 1 (guard (e (#t 2)) (+ 10 (raise 'a))))", "3"),
        (
            "(let ((n 5)) (guard (e (#t (+ n e))) (let ((n 1)) (raise n))))",
            "6",
        ),
    ]);
}

#[test]
fn an_error_that_no_clause_accepts_goes_on_outward() {
    check_values(&[
        (
            "(guard (e (#t (list 'outer e))) (guard (e ((string? e) 1)) (raise 'a)))",
            "(outer a)",
        ),
        (
            "(guard (e (#t (list 'outer e))) (guard (e (#t (raise (list e)))) (raise 'a)))",
            "(outer (a))",
        ),
        (
            "(guard (e (#t (error-object-message e))) (guard (e (#f 1)) (error \"no tab\")))",
            "\"no tab\"",
        ),
        (
            "(guard (e (#t (error-kind e))) (guard (e (#t (raise e))) (car '())))",
            "type",
        ),
    ]);
}

#[test]
fn an_error_that_no_clause_accepts_ends_at_the_call_that_failed() {
    let mut app = App::of(
        "(define-command 'run
  (lambda ()
    (guard (e (#f 1))
      (car '()))))",
    );

    let failure = app.run("run").failure();

    assert_eq!(failure.kind, Kind::Type);
    assert_eq!(failure.place.to_string(), "init.scm:4:7");
}

#[test]
fn an_error_of_each_kind_that_is_no_limit_is_handled() {
    check_values(&[
        ("(guard (e (#t (error-kind e))) (car))", "arguments"),
        ("(guard (e (#t (error-kind e))) (list-ref '(1) 1))", "value"),
        ("(guard (e (#t (error-kind e))) (/ 1 0))", "number"),
        (
            "(guard (e (#t (error-kind e))) (define-command 'a car))",
            "not-allowed-here",
        ),
        (
            "(guard (e (#t (error-kind e))) (letrec ((a b) (b 1)) a))",
            "not-yet-defined",
        ),
        ("(guard (e (#t (error-kind e))) (value 'wide))", "value"),
    ]);
}

#[test]
fn no_clause_receives_an_error_of_a_limit() {
    let rows = [
        ("(let loop () (loop))", Kind::LimitSteps),
        ("(letrec ((f (lambda () (+ 1 (f))))) (f))", Kind::LimitDepth),
        (
            "(let loop ((text \"0123456789\")) (loop (string-append text text)))",
            Kind::LimitMemory,
        ),
    ];
    for (body, kind) in rows {
        let body = format!("(guard (e (#t (log-message \"handled\"))) {body})");
        let mut app = with_command("", &body);

        assert_eq!(app.run("run").failure().kind, kind, "{body}");
        assert!(app.host.logged.is_empty(), "{body}");
    }
}

#[test]
fn no_clause_receives_the_end_of_a_wait_or_a_fault_of_hanji() {
    for (kind, message) in [
        (Kind::LimitWaiting, "the holder may still do what was asked"),
        (Kind::Internal, "the app lost its own list of tabs"),
    ] {
        let mut app = with_command("", "(guard (e (#t (log-message \"handled\"))) (open-tab))");
        app.host.replies.push_back(Reply::Fails(Objection {
            kind,
            message: message.to_owned(),
            expected: String::new(),
            found: String::new(),
            span: None,
        }));

        let failure = app.run("run").failure();

        assert_eq!(failure.kind, kind);
        assert_eq!(failure.message, message);
        assert_eq!(app.host.logged, Vec::<String>::new());
    }
}

#[test]
fn an_error_that_is_handled_gives_the_depth_of_its_calls_back() {
    let limits = Limits {
        depth: 20,
        ..Limits::of(Purpose::Running)
    };
    let mut app = with_command(
        "(define (fall n) (if (= n 0) (raise 'end) (+ 1 (fall (- n 1)))))
         (define (try) (guard (e (#t 1)) (fall 15)))",
        "(list (try) (try) (try))",
    );

    assert_eq!(app.run_within("run", limits).shown(), "(1 1 1)");
}

#[test]
fn an_error_that_was_kept_is_shown_as_a_value() {
    assert_eq!(
        ending_of("(guard (e (#t e)) (car '()))").shown(),
        "<an error of the kind type>"
    );
}
