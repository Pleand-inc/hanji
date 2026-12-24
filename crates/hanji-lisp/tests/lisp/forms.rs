use hanji_lisp::Kind;

use crate::host::{App, check_values, failure_of, with_command};

#[test]
fn each_function_and_each_branch_gives_the_result_that_r7rs_gives() {
    check_values(&[
        (
            "((lambda () (define a 1) (define b (+ a 1)) (* 10 b)))",
            "20",
        ),
        ("((lambda () (define (twice x) (* 2 x)) (twice 4)))", "8"),
        (
            "((lambda () (define (rest-of a . b) b) (rest-of 1 2 3)))",
            "(2 3)",
        ),
        ("((lambda (x) (+ x x)) 4)", "8"),
        ("((lambda x x) 3 4)", "(3 4)"),
        ("((lambda (x y . z) z) 3 4 5 6)", "(5 6)"),
        ("(if (> 3 2) 'yes 'no)", "yes"),
        ("(if (> 2 3) 'yes 'no)", "no"),
        ("(if (> 3 2) (- 3 2) (+ 3 2))", "1"),
        ("(cond ((> 3 2) 'greater) ((< 3 2) 'less))", "greater"),
        (
            "(cond ((> 3 3) 'greater) ((< 3 3) 'less) (else 'equal))",
            "equal",
        ),
        ("(cond (#f 1) ((memq 'b '(a b c))) (else 3))", "(b c)"),
        ("(cond (#f 1) (2 3 4))", "4"),
        (
            "(case (* 2 3) ((2 3 5 7) 'prime) ((1 4 6 8 9) 'composite))",
            "composite",
        ),
        (
            "(case (car '(c d)) ((a e i o u) 'vowel) (else 'consonant))",
            "consonant",
        ),
        ("(case 1 ((1) 2 3) (else 4))", "3"),
        ("(when #t 1 2)", "2"),
        ("(when (= 1 1) 'one)", "one"),
        ("(when (= 1 2) (car '()))", "#f"),
        ("(unless #f 1 2)", "2"),
        ("(unless (= 1 2) 'other)", "other"),
        ("(unless (= 1 1) (car '()))", "#f"),
        ("(and (= 2 2) (> 2 1))", "#t"),
        ("(and (= 2 2) (< 2 1) (car '()))", "#f"),
        ("(and 1 2 'c '(f g))", "(f g)"),
        ("(and)", "#t"),
        ("(or (= 2 2) (car '()))", "#t"),
        ("(or #f #f #f)", "#f"),
        ("(or (memq 'b '(a b c)) (car '()))", "(b c)"),
        ("(or)", "#f"),
    ]);
}

#[test]
fn each_binding_and_each_sequence_gives_the_result_that_r7rs_gives() {
    check_values(&[
        ("(let ((x 2) (y 3)) (* x y))", "6"),
        (
            "(let ((x 2) (y 3)) (let ((x 7) (z (+ x y))) (* z x)))",
            "35",
        ),
        ("(let () 5)", "5"),
        ("(let ((x 1)) (define y 2) (+ x y))", "3"),
        ("(let* ((x 1) (y (+ x 1))) (* x y 10))", "20"),
        ("(let ((x 2)) (let* ((x 7) (z (+ x 1))) (* z x)))", "56"),
        ("(let* ((x 1) (x (+ x 1)) (x (* x 10))) x)", "20"),
        ("(let* () 5)", "5"),
        (
            "(letrec ((even (lambda (n) (if (= n 0) #t (odd (- n 1))))) (odd (lambda (n) (if (= n 0) #f (even (- n 1)))))) (even 88))",
            "#t",
        ),
        (
            "(letrec ((f (lambda (n) (if (= n 0) 1 (* n (f (- n 1))))))) (f 5))",
            "120",
        ),
        ("(letrec () 5)", "5"),
        (
            "(let loop ((i 0) (made '())) (if (= i 3) made (loop (+ i 1) (cons i made))))",
            "(2 1 0)",
        ),
        ("(let loop () 5)", "5"),
        (
            "(let ((loop 3)) (let loop ((n loop)) (if (= n 0) 'done (loop (- n 1)))))",
            "done",
        ),
        ("(begin 1 2 3)", "3"),
        ("(begin (+ 1 1))", "2"),
        ("(+ (begin 1 2) (begin 3))", "5"),
    ]);
}

#[test]
fn each_quotation_and_each_guard_gives_the_result_that_r7rs_gives() {
    check_values(&[
        ("(quote a)", "a"),
        ("(quote (+ 1 2))", "(+ 1 2)"),
        ("''a", "(quote a)"),
        ("(quasiquote (list (unquote (+ 1 2)) 4))", "(list 3 4)"),
        (
            "(let ((name 'a)) `(list ,name ',name))",
            "(list a (quote a))",
        ),
        ("`(a ,(+ 1 2) ,@(map abs '(4 -5 6)) b)", "(a 3 4 5 6 b)"),
        (
            "`((foo ,(- 10 3)) ,@(cdr '(c)) . ,(car '(cons)))",
            "<the list ((foo 7) . cons)>",
        ),
        ("(cdr `(1 . ,(+ 1 1)))", "2"),
        ("`(1 ,@'() 2)", "(1 2)"),
        ("(quasiquote (1 (unquote-splicing (list 2 3))))", "(1 2 3)"),
        ("`(a `(b ,(c d)))", "(a (quasiquote (b (unquote (c d)))))"),
        (
            "`(a `(b ,(c ,(+ 1 2))))",
            "(a (quasiquote (b (unquote (c 3)))))",
        ),
        ("`,(+ 1 2)", "3"),
        ("`(1 2)", "(1 2)"),
        (
            "(guard (e ((symbol? e) (list 'symbol e))) (raise 'boom))",
            "(symbol boom)",
        ),
        (
            "(guard (e ((assq 'a e)) ((assq 'b e))) (raise (list (cons 'a 42))))",
            "<the list (a . 42)>",
        ),
        ("(guard (e ((string? e) 1) (else 2)) (raise 'boom))", "2"),
    ]);
}

#[test]
fn a_definition_at_the_start_of_a_body_is_a_name_of_that_body() {
    let mut app = App::of(
        "(define x 1)
         (define (f) (define x 2) (+ x 1))
         (define-command 'run (lambda () (list (f) x)))
         (define-command 'begun (lambda () (begin (define x 5) (define y 6)) (* x y)))",
    );

    assert_eq!(app.run("run").shown(), "(3 1)");
    assert_eq!(app.run("begun").shown(), "30");
}

#[test]
fn a_form_whose_result_r7rs_leaves_open_gives_false() {
    check_values(&[
        ("(if #f 1)", "#f"),
        ("(when #f 1)", "#f"),
        ("(unless #t 1)", "#f"),
        ("(cond (#f 1))", "#f"),
        ("(case 3 ((1) 1))", "#f"),
        ("(for-each car '())", "#f"),
        ("(for-each car '((1)))", "#f"),
    ]);
}

#[test]
fn arguments_and_the_first_values_of_a_let_are_evaluated_from_the_left() {
    let two = "(open-tab :folder \"~/a\") (open-tab :folder \"~/b\")";
    let [first, second] = ["~/a", "~/b"].map(|folder| format!("(open-tab :folder \"{folder}\")"));
    for body in [
        format!("(list {two})"),
        format!("(let ((a {first}) (b {second})) (list a b))"),
    ] {
        let mut app = with_command("", &body);

        assert_eq!(app.run("run").shown(), "(1 2)", "{body}");
        assert_eq!(
            app.host.asked[1..],
            [first.clone(), second.clone()],
            "{body}"
        );
    }
}

#[test]
fn false_alone_is_false_in_each_form() {
    check_values(&[
        ("(if '() 1 2)", "1"),
        ("(if 0 1 2)", "1"),
        ("(cond ('() 1) (else 2))", "1"),
        ("(when 0 1)", "1"),
        ("(unless \"\" 1)", "#f"),
        ("(and 0 1)", "1"),
        ("(or '() 1)", "()"),
        ("(not 0)", "#f"),
        ("(if #f 1 2)", "2"),
        ("(cond (#f 1) (else 2))", "2"),
        ("(when #f 1)", "#f"),
        ("(unless #f 1)", "1"),
        ("(and #f 1)", "#f"),
        ("(or #f 1)", "1"),
        ("(not #f)", "#t"),
    ]);
}

#[test]
fn a_form_with_another_count_of_parts_is_an_error() {
    let rows = [
        "(define a)",
        "(define a 1 2)",
        "(lambda (x))",
        "(if 1)",
        "(if 1 2 3 4)",
        "(cond)",
        "(case)",
        "(case 1)",
        "(when 1)",
        "(let ((a 1)))",
        "(let loop ((a 1)))",
        "(let* ((a 1)))",
        "(list (begin))",
        "(quote)",
        "(quote a b)",
        "(quasiquote)",
        "(guard (e (#t 1)))",
        "(guard (e) 1)",
        "(lambda () (define a 1))",
        "(cond (else))",
    ];
    for text in rows {
        assert_eq!(failure_of(text).kind, Kind::Arguments, "{text}");
    }
}

#[test]
fn a_form_with_a_part_of_another_shape_is_an_error() {
    let rows = [
        ("(define (3) 1)", 10),
        ("(define () 1)", 9),
        ("(let 3 1)", 6),
        ("(let (a) 1)", 7),
        ("(let ((a 1 2)) 1)", 7),
        ("(cond 1)", 7),
        ("(cond ())", 7),
        ("(case 1 (1 2))", 10),
        ("(guard e 1)", 8),
        ("()", 1),
        ("(car . 1)", 1),
    ];
    for (text, column) in rows {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::Type, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
    }
}

#[test]
fn a_form_that_is_not_well_made_is_an_error_in_a_function_that_nothing_calls() {
    for (text, kind, column) in [
        ("(define (f) (if))", Kind::Arguments, 13),
        ("(define (f) (let ((x)) x))", Kind::Type, 19),
        ("(define (f) (lambda (x x) x))", Kind::Duplicate, 24),
    ] {
        let failure = failure_of(text);

        assert_eq!(failure.kind, kind, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
    }
}

#[test]
fn a_form_in_another_place_than_its_own_is_an_error() {
    let rows = [
        ("(list (define a 1))", 7),
        ("(lambda () 1 (define a 1))", 14),
        ("(if 1 (define a 1))", 7),
        ("(cond (else 1) (2 3))", 7),
        ("(case 1 (else 1) ((2) 3))", 9),
        ("(guard (e (else 1) (2 3)) 1)", 11),
        ("(else 1)", 1),
        ("(unquote 1)", 1),
        (",@'(1)", 1),
        ("`,@'(1)", 2),
        ("(list if)", 7),
    ];
    for (text, column) in rows {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::NotAllowedHere, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
    }
}

#[test]
fn the_arrow_of_a_clause_is_a_name_like_any_other() {
    let failure = failure_of("(cond (1 => abs))");

    assert_eq!(failure.kind, Kind::UnknownName);
    assert_eq!(failure.place.column, 10);
}

#[test]
fn one_binding_names_a_thing_once() {
    for (text, column) in [
        ("(lambda (a a) 1)", 12),
        ("(lambda (a . a) 1)", 14),
        ("(let ((a 1) (a 2)) a)", 14),
        ("(letrec ((a 1) (a 2)) a)", 17),
        ("(lambda () (define a 1) (define a 2) a)", 33),
    ] {
        let failure = failure_of(text);

        assert_eq!(failure.kind, Kind::Duplicate, "{text}");
        assert_eq!(failure.place.column, column, "{text}");
        assert!(failure.message.contains("init.scm:1:"), "{text}: {failure}");
    }
}
