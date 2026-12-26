#![cfg(test)]

use hanji_configuration::lines::meaning::Act;
use hanji_configuration::terminal::colors::Rgb;
use hanji_lisp::Kind;

use crate::world::{act, acts, assert_the_fault, fault};

fn color(name: &str, [light, dark]: [Rgb; 2]) -> Act {
    Act::SetsAColor {
        name: name.to_owned(),
        light,
        dark,
    }
}

#[test]
fn two_colours_are_the_light_one_and_the_dark_one() {
    assert_eq!(
        acts("set terminal-foreground #222222 #dddddd\nset terminal-background #fafafa #101010"),
        [
            color(
                "terminal-foreground",
                [Rgb::new(0x22, 0x22, 0x22), Rgb::new(0xdd, 0xdd, 0xdd)]
            ),
            color(
                "terminal-background",
                [Rgb::new(0xfa, 0xfa, 0xfa), Rgb::new(0x10, 0x10, 0x10)]
            ),
        ]
    );
}

#[test]
fn one_colour_is_that_of_both_appearances() {
    for (name, written, read) in [
        ("terminal-color-1", "#ff0000", Rgb::new(0xff, 0, 0)),
        ("terminal-cursor", "#ff8800", Rgb::new(0xff, 0x88, 0)),
        ("terminal-selection", "#334455", Rgb::new(0x33, 0x44, 0x55)),
        ("terminal-color-15", "#fefefeff", Rgb::new(0xfe, 0xfe, 0xfe)),
    ] {
        assert_eq!(
            act(&format!("set {name} {written}")),
            color(name, [read, read])
        );
    }
}

#[test]
fn a_word_that_is_no_colour_is_told_with_the_two_forms() {
    for word in ["red", "12"] {
        let line = format!("set terminal-foreground {word}");
        assert_the_fault(&line, Kind::Value, word);
        let failure = fault(&line).failure;
        for form in ["`#rrggbb`", "`#rrggbbaa`"] {
            assert!(failure.expected.contains(form), "{failure}");
        }
    }
}

#[test]
fn a_colour_that_is_not_opaque_is_told_with_the_opacity() {
    for (line, at) in [
        ("set terminal-background #00000080", "#00000080"),
        ("set terminal-background #000000 #111111fe", "#111111fe"),
    ] {
        assert_the_fault(line, Kind::Value, at);
        let failure = fault(line).failure;
        assert!(failure.expected.contains("`opacity`"), "{failure}");
    }
}

#[test]
fn another_count_of_colours_is_a_fault() {
    assert_the_fault("set terminal-cursor", Kind::Arguments, "terminal-cursor");
    assert_the_fault(
        "set terminal-cursor #111111 #222222 #333333",
        Kind::Arguments,
        "#333333",
    );
}
