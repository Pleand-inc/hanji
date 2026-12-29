#![cfg(test)]

use hanji_configuration::lines::meaning::ValueOfAToken;
use hanji_lisp::{Data, Kind};

use crate::world::{act, acts, assert_the_fault, colors, fault, points, token};

const A_COLOR: &str = "a colour of the form `#rrggbb` or `#rrggbbaa` in hexadecimal digits";

#[test]
fn two_colours_are_the_light_one_and_the_dark_one() {
    assert_eq!(
        act("set color-background-shown #d2e3ff #24344f"),
        token("color-background-shown", colors("#d2e3ff", "#24344f"))
    );
}

#[test]
fn one_colour_is_that_of_both_appearances() {
    assert_eq!(
        act("set color-border-edge #7a7a7a"),
        token("color-border-edge", colors("#7a7a7a", "#7a7a7a"))
    );
}

#[test]
fn a_colour_of_the_window_may_let_through_what_is_behind_it() {
    assert_eq!(
        act("set color-background-hover #d2e3ff80"),
        token("color-background-hover", colors("#d2e3ff80", "#d2e3ff80"))
    );
}

#[test]
fn a_size_takes_a_number() {
    assert_eq!(
        acts("set size-row 54\nset text-name 15.5\nset spacing-rows 6\nset radius-control 0"),
        [
            token("size-row", points(54)),
            token("text-name", ValueOfAToken::Number(Data::Decimal(15.5))),
            token("spacing-rows", points(6)),
            token("radius-control", points(0)),
        ]
    );
}

#[test]
fn a_share_takes_a_number_with_its_mark() {
    assert_eq!(
        act("set size-drawer 50%"),
        token("size-drawer", ValueOfAToken::Percentage(Data::Integer(50)))
    );
}

#[test]
fn a_size_in_the_other_form_is_told_with_the_form_that_is_taken() {
    for (line, value, form) in [
        ("set size-row 50%", "50%", "without `%`"),
        ("set size-drawer 300", "300", "with `%` after it"),
        ("set size-drawer 50", "50", "with `%` after it"),
    ] {
        assert_the_fault(line, Kind::Value, value);
        let failure = fault(line).failure;
        assert!(failure.expected.contains(form), "{failure}");
    }
}

#[test]
fn a_value_that_the_token_does_not_take_is_told_with_what_it_takes() {
    for (name, value, taken) in [
        ("text-name", "5", "a number from 6 to 72 without `%`"),
        ("text-name", "73", "a number from 6 to 72 without `%`"),
        ("size-list", "-1", "a number from 0 to 10000 without `%`"),
        ("size-list", "10001", "a number from 0 to 10000 without `%`"),
        ("spacing-row", "-1", "a number from 0 to 1000 without `%`"),
        ("spacing-row", "1001", "a number from 0 to 1000 without `%`"),
        (
            "radius-control",
            "-1",
            "a number from 0 to 1000 without `%`",
        ),
        (
            "radius-control",
            "1001",
            "a number from 0 to 1000 without `%`",
        ),
        (
            "size-drawer",
            "-1%",
            "a number from 0 to 100 with `%` after it",
        ),
        (
            "size-drawer",
            "101%",
            "a number from 0 to 100 with `%` after it",
        ),
        (
            "size-row",
            "#ffffff",
            "a number from 0 to 10000 without `%`",
        ),
        ("color-text-primary", "12", A_COLOR),
        ("color-text-primary", "red", A_COLOR),
        ("color-text-primary", "#12345", A_COLOR),
    ] {
        let line = format!("set {name} {value}");
        assert_the_fault(&line, Kind::Value, value);
        assert_eq!(fault(&line).failure.expected, taken, "{line}");
    }
}

#[test]
fn a_wrong_dark_colour_is_told_at_its_own_place() {
    assert_the_fault("set color-text-primary #111111 red", Kind::Value, "red");
}

#[test]
fn the_ends_of_the_ranges_are_taken() {
    for (name, value) in [
        ("text-name", 6),
        ("text-name", 72),
        ("size-list", 0),
        ("size-list", 10_000),
        ("spacing-row", 0),
        ("spacing-row", 1_000),
        ("radius-control", 0),
        ("radius-control", 1_000),
    ] {
        let line = format!("set {name} {value}");
        assert_eq!(act(&line), token(name, points(value)), "{line}");
    }
    for share in [0, 100] {
        assert_eq!(
            act(&format!("set size-drawer {share}%")),
            token(
                "size-drawer",
                ValueOfAToken::Percentage(Data::Integer(share))
            )
        );
    }
}

#[test]
fn another_count_of_values_is_a_fault() {
    for (line, at) in [
        ("set color-text-primary", "color-text-primary"),
        ("set color-text-primary #111111 #eeeeee #777777", "#777777"),
        ("set size-row 54 60", "60"),
        ("set size-row", "size-row"),
        ("set size-drawer 50 %", "%"),
    ] {
        assert_the_fault(line, Kind::Arguments, at);
    }
}
