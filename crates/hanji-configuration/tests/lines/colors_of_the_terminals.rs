#![cfg(test)]

use hanji_configuration::lines::meaning::Act;
use hanji_configuration::terminal::colors::Rgb;
use hanji_lisp::Kind;

use crate::world::{act, acts, assert_the_fault, fault};

const THE_THREE_THAT_CAN_BE_OFF: [&str; 3] = [
    "terminal-bold",
    "terminal-cursor-text",
    "terminal-selection-text",
];

fn color(name: &str, in_each: [Rgb; 2]) -> Act {
    color_or_none(name, in_each.map(Some))
}

fn color_or_none(name: &str, [light, dark]: [Option<Rgb>; 2]) -> Act {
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
fn each_of_the_three_takes_a_colour_and_off_in_either_place() {
    let light = Rgb::new(0xaa, 0, 0);
    let dark = Rgb::new(0xff, 0xaa, 0);
    for name in THE_THREE_THAT_CAN_BE_OFF {
        for (values, in_each) in [
            ("#aa0000 #ffaa00", [Some(light), Some(dark)]),
            ("off #ffaa00", [None, Some(dark)]),
            ("#aa0000 off", [Some(light), None]),
            ("off", [None, None]),
        ] {
            assert_eq!(
                act(&format!("set {name} {values}")),
                color_or_none(name, in_each),
                "{values}"
            );
        }
    }
}

fn assert_told_with_the_forms((name, word): (&str, &str), gives_off: bool) {
    let line = format!("set {name} {word}");
    assert_the_fault(&line, Kind::Value, word);
    let failure = fault(&line).failure;
    for form in ["`#rrggbb`", "`#rrggbbaa`"] {
        assert!(failure.expected.contains(form), "{failure}");
    }
    assert_eq!(failure.expected.contains("`off`"), gives_off, "{failure}");
}

#[test]
fn a_word_that_is_no_colour_is_told_with_the_two_forms() {
    for word in ["red", "12"] {
        assert_told_with_the_forms(("terminal-foreground", word), false);
    }
}

#[test]
fn off_is_no_colour_where_the_terminals_always_have_one() {
    let names = [
        "terminal-foreground",
        "terminal-background",
        "terminal-cursor",
        "terminal-selection",
        "terminal-color-1",
    ];
    for name in names {
        assert_told_with_the_forms((name, "off"), false);
    }
}

#[test]
fn a_word_that_is_neither_a_colour_nor_off_is_told_with_both() {
    for named in THE_THREE_THAT_CAN_BE_OFF
        .into_iter()
        .zip(["bright", "on", "none"])
    {
        assert_told_with_the_forms(named, true);
    }
}

#[test]
fn a_colour_that_is_not_opaque_is_told_with_the_opacity() {
    for (line, at) in [
        ("set terminal-background #00000080", "#00000080"),
        ("set terminal-background #000000 #111111fe", "#111111fe"),
        ("set terminal-bold off #ffaa0080", "#ffaa0080"),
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
