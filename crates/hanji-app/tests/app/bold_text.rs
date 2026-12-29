#![cfg(test)]

use hanji_app::drawing::scene::Situation;
use hanji_app::drawing::screen::Row;
use hanji_configuration::pipe::picture::{Item, LineKind};
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_configuration::terminal::look::{Attribute, ColorOfACell, Look, Underline};

use crate::world::{
    BACKGROUND, TEXT, add_letters, cells, clusters, colors, fills_in, letters_in, lines_in,
    situation, terminal_with_a_row,
};

const BOLD_TEXT: Rgb = Rgb::new(255, 170, 0);
const DIRECT: ColorOfACell = ColorOfACell::Direct {
    red: 18,
    green: 52,
    blue: 86,
};

fn with_a_color_for_bold_text() -> Situation {
    Situation {
        colors: Colors {
            bold: Some(BOLD_TEXT),
            ..colors()
        },
        ..situation()
    }
}

fn with_bright_bold_text() -> Situation {
    Situation {
        bold_is_bright: true,
        ..situation()
    }
}

fn bold_in(text: ColorOfACell) -> Look {
    Look {
        text,
        ..Look::default().with(Attribute::Bold)
    }
}

fn drawn_in(look: Look, situation: &Situation) -> Vec<Item> {
    let mut row = Row::default();
    add_letters(&mut row, look, "a");
    terminal_with_a_row(row).items(situation)
}

fn color_of_the_letter(look: Look, situation: &Situation) -> Color {
    let letters = letters_in(&drawn_in(look, situation));
    assert_eq!(letters.len(), 1, "{look:?}");
    letters[0].1
}

fn assert_that_what_follows_the_text_has(color: Rgb, (look, situation): (Look, &Situation)) {
    for (with_a_line, kind) in [
        (
            Look {
                underline: Underline::Straight,
                ..look
            },
            LineKind::Straight,
        ),
        (look.with(Attribute::StruckOut), LineKind::ThroughTheLetters),
        (look.with(Attribute::Overlined), LineKind::AboveTheLetters),
    ] {
        let lines = lines_in(&drawn_in(with_a_line, situation));
        assert_eq!(lines, [(kind, 1, color.opaque())]);
    }
    let faint = color_of_the_letter(look.with(Attribute::Faint), situation);
    assert_eq!(faint, color.halfway_to(BACKGROUND).opaque());
    let reversed = drawn_in(look.with(Attribute::Reversed), situation);
    assert_eq!(fills_in(&reversed), [(cells(0, 0, 1), color.opaque())]);
}

#[test]
fn bold_text_without_a_color_has_the_one_for_bold_text_beside_plain_text() {
    let mut row = Row::default();
    add_letters(&mut row, Look::default(), "a");
    add_letters(&mut row, bold_in(ColorOfACell::Default), "b");
    let terminal = terminal_with_a_row(row);
    for (situation, of_the_bold_letter) in [
        (with_a_color_for_bold_text(), BOLD_TEXT),
        (situation(), TEXT),
    ] {
        assert_eq!(
            letters_in(&terminal.items(&situation)),
            [
                (clusters(&[(0, 1, "a")]), TEXT.opaque()),
                (clusters(&[(1, 1, "b")]), of_the_bold_letter.opaque()),
            ]
        );
    }
}

#[test]
fn bold_text_in_a_color_of_the_program_keeps_it_beside_a_color_for_bold_text() {
    for (text, color) in [
        (DIRECT, Rgb::new(18, 52, 86)),
        (ColorOfACell::OfThePalette(110), Rgb::new(135, 175, 215)),
        (ColorOfACell::OfThePalette(1), colors().named[1]),
    ] {
        let drawn = color_of_the_letter(bold_in(text), &with_a_color_for_bold_text());
        assert_eq!(drawn, color.opaque(), "{text:?}");
    }
}

#[test]
fn what_takes_its_color_from_the_text_has_the_one_for_bold_text() {
    let bold = bold_in(ColorOfACell::Default);
    assert_that_what_follows_the_text_has(BOLD_TEXT, (bold, &with_a_color_for_bold_text()));
}

#[test]
fn bold_text_in_each_of_the_named_colors_0_to_7_has_the_bright_one() {
    for number in 0..8_u8 {
        let look = bold_in(ColorOfACell::OfThePalette(number));
        let bright = colors().named[usize::from(number) + 8];
        assert_eq!(
            color_of_the_letter(look, &with_bright_bold_text()),
            bright.opaque(),
            "{number}"
        );
    }
}

#[test]
fn bold_text_in_another_color_has_no_brighter_one() {
    for (text, color) in [
        (ColorOfACell::Default, TEXT),
        (ColorOfACell::OfThePalette(8), colors().named[8]),
        (ColorOfACell::OfThePalette(9), colors().named[9]),
        (ColorOfACell::OfThePalette(110), Rgb::new(135, 175, 215)),
        (DIRECT, Rgb::new(18, 52, 86)),
    ] {
        let drawn = color_of_the_letter(bold_in(text), &with_bright_bold_text());
        assert_eq!(drawn, color.opaque(), "{text:?}");
    }
}

#[test]
fn text_that_is_not_bold_stays_in_its_named_color() {
    let red = Look {
        text: ColorOfACell::OfThePalette(1),
        ..Look::default()
    };
    assert_eq!(
        color_of_the_letter(red, &with_bright_bold_text()),
        colors().named[1].opaque()
    );
}

#[test]
fn the_background_and_the_underline_of_bright_text_keep_their_named_colors() {
    let look = Look {
        background: ColorOfACell::OfThePalette(1),
        underline: Underline::Straight,
        color_of_the_underline: ColorOfACell::OfThePalette(2),
        ..bold_in(ColorOfACell::OfThePalette(3))
    };
    let items = drawn_in(look, &with_bright_bold_text());
    let named = colors().named.map(Rgb::opaque);
    assert_eq!(letters_in(&items), [(clusters(&[(0, 1, "a")]), named[11])]);
    assert_eq!(fills_in(&items), [(cells(0, 0, 1), named[1])]);
    assert_eq!(lines_in(&items), [(LineKind::Straight, 1, named[2])]);
}

#[test]
fn what_takes_its_color_from_the_text_has_the_bright_one() {
    let bold = bold_in(ColorOfACell::OfThePalette(1));
    let bright = colors().named[9];
    assert_that_what_follows_the_text_has(bright, (bold, &with_bright_bold_text()));
}

#[test]
fn the_color_for_bold_text_and_the_bright_ones_each_keep_their_own_text() {
    let both = Situation {
        bold_is_bright: true,
        ..with_a_color_for_bold_text()
    };
    for (text, color) in [
        (ColorOfACell::Default, BOLD_TEXT),
        (ColorOfACell::OfThePalette(1), colors().named[9]),
    ] {
        let drawn = color_of_the_letter(bold_in(text), &both);
        assert_eq!(drawn, color.opaque(), "{text:?}");
    }
}
