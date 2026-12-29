#![cfg(test)]

use hanji_lisp::{Configuration, Data, DefinedTable, Function, Loading, Reply, Span, Turn};

use crate::host::{App, read};

const STEPS_AT_ONCE: usize = 1_000;

fn loaded_with_the_calls(mut loading: Loading) -> (Configuration, Vec<Span>) {
    let mut calls = Vec::new();
    loop {
        match loading.advance(STEPS_AT_ONCE) {
            Turn::Paused => {}
            Turn::Asked(call) => {
                calls.push(call.span);
                loading.reply(Reply::Value(Data::Boolean(true)));
            }
            Turn::Ended(result) => {
                result.unwrap();
                return (loading.end().unwrap(), calls);
            }
        }
    }
}

#[test]
fn the_names_that_the_files_define_are_known_after_loading() {
    let app = App::of_files(&[
        ("init.scm", "(define (f) 1) (load \"b.scm\")"),
        ("b.scm", "(define sizes (table :row 30))"),
    ]);

    assert_eq!(app.configuration.defined_names(), ["f", "sizes"]);
}

#[test]
fn a_function_has_each_name_that_is_defined_as_it() {
    let app = App::of(
        "(define (f view) (row)) (define g f) (define (h view) (row))
         (define-part :window f) (define-part :tab-bar (lambda (view) (row)))",
    );
    let names_of = |function: Function| app.configuration.names_of(function);

    assert_eq!(names_of(app.part(":window")), ["f", "g"]);
    assert_eq!(names_of(app.part(":tab-bar")), Vec::<String>::new());
}

#[test]
fn the_tables_of_a_file_are_told_with_their_keys() {
    let app = App::of_files(&[
        ("init.scm", "(define other (table :a 1)) (load \"b.scm\")"),
        (
            "b.scm",
            "(define sizes (table :row 30 :mark 14)) (define count 2)",
        ),
    ]);

    assert_eq!(
        app.configuration.tables_defined_in("b.scm"),
        [DefinedTable {
            name: "sizes".to_owned(),
            keys: vec![":row".to_owned(), ":mark".to_owned()],
        }]
    );
}

#[test]
fn the_defined_functions_that_a_form_calls_are_those_at_the_head_of_a_call_inside_it() {
    let loading = read(&[(
        "init.scm",
        "(define (f) (row)) (define (g x) x) (define (h) (f))
(define-command 'one (lambda () (g (f))))
(define-command 'two (lambda () (map g (list 1)) (let ((f car)) (f (list 2)))))",
    )]);
    let (configuration, calls) = loaded_with_the_calls(loading.unwrap());
    let mut called = calls
        .into_iter()
        .map(|call| configuration.defined_functions_called_in(call));

    let mut by_the_first = called.next().unwrap();
    by_the_first.sort();
    assert_eq!(by_the_first, ["f", "g"]);
    assert_eq!(called.next().unwrap(), Vec::<String>::new());
}
