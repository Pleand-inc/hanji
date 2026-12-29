#![cfg(test)]

use hanji_configuration::lines::meaning::Act;
use hanji_lisp::{Data, Kind};

use crate::world::{act, assert_the_fault, text};

fn arguments_of(line: &str) -> Vec<Data> {
    let bound = act(line);
    let Act::Binds { arguments, .. } = bound else {
        panic!("{bound:?}");
    };
    arguments.into_iter().map(|one| one.data).collect()
}

#[test]
fn a_bind_gives_its_words_with_their_places() {
    let bound = act("  bind cmd+1 select-tab-at 1");

    let Act::Binds {
        key,
        command,
        arguments,
    } = bound
    else {
        panic!("{bound:?}");
    };
    assert_eq!((key.text.as_str(), key.place.column), ("cmd+1", 8));
    assert_eq!(
        (command.text.as_str(), command.place.column),
        ("select-tab-at", 14)
    );
    assert_eq!(arguments.len(), 1);
    assert_eq!(arguments[0].place.column, 28);
}

#[test]
fn a_key_and_a_command_are_enough() {
    assert_eq!(arguments_of("bind cmd+k new-tab"), []);
}

#[test]
fn an_argument_that_reads_as_a_number_is_that_number() {
    assert_eq!(
        arguments_of("bind cmd+opt+3 run 3 -2 1.5"),
        [Data::Integer(3), Data::Integer(-2), Data::Decimal(1.5)]
    );
}

#[test]
fn every_other_argument_is_a_text() {
    assert_eq!(
        arguments_of("bind cmd+opt+w run \"~/my work\" ~/work \"3\" 1e3 #t"),
        ["~/my work", "~/work", "3", "1e3", "#t"].map(text)
    );
}

#[test]
fn a_number_that_does_not_fit_is_a_fault_as_in_a_scheme_file() {
    let too_large = "9223372036854775808";
    assert_the_fault(
        &format!("bind cmd+k run {too_large}"),
        Kind::Number,
        too_large,
    );
    let endless = format!("{}.0", "9".repeat(400));
    assert_the_fault(&format!("bind cmd+k run {endless}"), Kind::Number, &endless);
}

#[test]
fn a_bind_without_a_command_is_a_fault() {
    assert_the_fault("bind cmd+k", Kind::Arguments, "cmd+k");
    assert_the_fault("bind", Kind::Arguments, "bind");
}

#[test]
fn an_unbind_gives_its_key_with_its_place() {
    let unbound = act("unbind cmd+o");

    let Act::Unbinds { key } = unbound else {
        panic!("{unbound:?}");
    };
    assert_eq!((key.text.as_str(), key.place.column), ("cmd+o", 8));
}

#[test]
fn an_unbind_takes_one_key() {
    assert_the_fault("unbind", Kind::Arguments, "unbind");
    assert_the_fault("unbind cmd+o cmd+t", Kind::Arguments, "cmd+t");
}
