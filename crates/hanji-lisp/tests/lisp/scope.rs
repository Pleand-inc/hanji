use hanji_lisp::Kind;

use crate::host::{App, check_values, failure_of, with_command};

#[test]
fn a_name_means_the_same_in_the_place_of_a_function_and_of_an_argument() {
    check_values(&[
        ("(map string-length '(\"a\" \"bc\"))", "(1 2)"),
        ("(let ((f string-length)) (f \"ab\"))", "2"),
        ("((lambda (f) (f \"ab\")) string-length)", "2"),
    ]);
}

#[test]
fn a_function_reads_the_binding_of_the_text_around_it_and_not_of_its_caller() {
    let mut app = with_command(
        "(define width 1) (define (read-width) width)",
        "(let ((width 2)) (list (read-width) width))",
    );

    assert_eq!(app.run("run").shown(), "(1 2)");
}

#[test]
fn a_function_keeps_the_bindings_of_the_form_that_ended_around_it() {
    let mut app = with_command(
        "(define add-two (let ((n 2)) (lambda (x) (+ x n))))",
        "(add-two 1)",
    );

    assert_eq!(app.run("run").shown(), "3");
}

#[test]
fn a_name_means_the_nearest_binding() {
    check_values(&[
        ("(let ((n 1)) (let ((n 2)) n))", "2"),
        ("(let ((n 1)) (let ((m 2)) n))", "1"),
        ("(let ((n 1)) (list (let ((n 2)) n) n))", "(2 1)"),
        ("(let ((n 1)) (let* ((m n) (n 2)) (list m n)))", "(1 2)"),
    ]);
}

#[test]
fn a_parameter_or_a_let_may_use_a_name_of_the_language() {
    let mut app = App::of(
        "(define (first-of list) (car list))
         (define (bound) (let ((list 5)) list))
         (define-command 'run (lambda () (list (first-of '(1 2)) (bound))))",
    );

    assert_eq!(app.run("run").shown(), "(1 5)");
}

#[test]
fn a_parameter_that_has_the_name_of_a_form_is_a_value() {
    check_values(&[("((lambda (if) (+ if 1)) 2)", "3")]);
}

#[test]
fn a_file_defines_no_name_of_the_language_or_of_the_app_anew() {
    let rows = [
        (
            "(define (list x) x)",
            10,
            "the language has the name `list`",
        ),
        ("(define if 1)", 9, "the language has the name `if`"),
        (
            "(define (open-tab) #f)",
            10,
            "the app has the name `open-tab`",
        ),
    ];
    for (text, column, message) in rows {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::Duplicate, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
        assert_eq!(failure.message, message, "{text}");
    }
}

#[test]
fn a_call_in_tail_position_takes_no_depth() {
    let mut app = with_command("", "(let count ((n 0)) (if (= n 50000) n (count (+ n 1))))");

    let ended = app.run("run");

    assert_eq!(ended.spent.deepest, 0);
    assert_eq!(ended.shown(), "50000");
}

#[test]
fn each_tail_position_takes_no_depth() {
    let bodies = [
        "(if (= n 0) 'done (f (- n 1)))",
        "(if (> n 0) (f (- n 1)) 'done)",
        "(cond ((= n 0) 'done) (else (f (- n 1))))",
        "(cond ((> n 0) (f (- n 1))) (else 'done))",
        "(case n ((0) 'done) (else (f (- n 1))))",
        "(or (and (= n 0) 'done) (f (- n 1)))",
        "(if (= n 0) 'done (and #t (f (- n 1))))",
        "(if (= n 0) 'done (when #t (f (- n 1))))",
        "(if (= n 0) 'done (unless #f (f (- n 1))))",
        "(if (= n 0) 'done (let ((m (- n 1))) (f m)))",
        "(if (= n 0) 'done (let* ((m (- n 1))) (f m)))",
        "(if (= n 0) 'done (letrec ((m (lambda () (- n 1)))) (f (m))))",
        "(if (= n 0) 'done (let () (define m (- n 1)) (f m)))",
        "(if (= n 0) 'done (begin 1 (f (- n 1))))",
        "(if (= n 0) 'done (apply f (list (- n 1))))",
        "(if (= n 0) 'done (g n))",
    ];
    for body in bodies {
        let definitions = format!("(define (f n) {body}) (define (g n) (f (- n 1)))");
        let mut app = with_command(&definitions, "(f 20000)");

        assert_eq!(app.run("run").shown(), "done", "{body}");
    }
}
