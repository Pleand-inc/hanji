#![cfg(test)]

use hanji_lisp::{Data, Kind, Read, ReadForm, read_forms};

fn read(text: &str) -> Vec<ReadForm> {
    read_forms("a.scm", text).unwrap()
}

fn atoms_of(form: &ReadForm) -> Vec<Read> {
    form.forms().iter().map(|form| form.read.clone()).collect()
}

#[test]
fn a_list_is_read_with_each_kind_of_what_stands_in_it() {
    let forms = read("(a 1 2.5 #t \"b\")");

    let wanted = [
        Data::Symbol("a".to_owned()),
        Data::Integer(1),
        Data::Decimal(2.5),
        Data::Boolean(true),
        Data::Text("b".to_owned()),
    ];
    assert_eq!(atoms_of(&forms[0]), wanted.map(Read::Atom));
}

#[test]
fn a_quoted_list_is_a_list_that_starts_with_its_mark() {
    let forms = read("'(percent 40)");

    let [mark, list] = forms[0].forms() else {
        panic!("{forms:?}");
    };
    assert_eq!(mark.symbol(), Some("quote"));
    assert_eq!(list.forms()[0].symbol(), Some("percent"));
    assert_eq!(list.forms()[1].symbol(), None);
}

#[test]
fn each_form_tells_where_it_starts_and_ends() {
    let forms = read("(define a\n  '(b))\n7");

    let inside = &forms[0].forms()[2].place;
    assert_eq!(
        (
            inside.line,
            inside.column,
            inside.end_line,
            inside.end_column
        ),
        (2, 3, 2, 7)
    );
    assert_eq!(forms[1].place.to_string(), "a.scm:3:1");
}

#[test]
fn a_text_that_is_no_lisp_gives_its_failures() {
    let failures = read_forms("a.scm", "(a").unwrap_err();

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
    assert_eq!(failures[0].place.file, "a.scm");
}
