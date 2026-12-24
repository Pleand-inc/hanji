#![cfg(test)]

use hanji_engine::terminal::{Attribute, Color, Look, Terminal, Underline};

use crate::reading::{after, look_at, row_of, terminal_of};

const EVERY_LOOK: &str = "1;2;3;4;5;7;8;9;53;31;42;58;5;3";

type End = fn(&mut Look);

fn look_after(sequences: &str) -> Look {
    look_at(&after((10, 2), &format!("{sequences}x")), 1, 1)
}

fn color_of_a_number(number: u32) -> Color {
    let [_, red, green, blue] = number.to_be_bytes();
    Color::Direct { red, green, blue }
}

fn letter_in_the_color(number: u32) -> String {
    let [_, red, green, blue] = number.to_be_bytes();
    format!("\x1B[38;2;{red};{green};{blue}mx")
}

fn count_of_letters_with_their_own_color(terminal: &Terminal, first: u32) -> u32 {
    let mut place = 0;
    let mut count = 0;
    for row in 1..=terminal.size().rows {
        for column in 1..=terminal.size().columns {
            let color = color_of_a_number(first + place);
            count += u32::from(look_at(terminal, row, column).text == color);
            place += 1;
        }
    }
    count
}

#[test]
fn each_attribute_is_set_by_its_value_alone() {
    for (value, attribute) in [
        (1, Attribute::Bold),
        (2, Attribute::Faint),
        (3, Attribute::Italic),
        (5, Attribute::Blinking),
        (6, Attribute::Blinking),
        (7, Attribute::Reversed),
        (8, Attribute::Hidden),
        (9, Attribute::StruckOut),
        (53, Attribute::Overlined),
    ] {
        assert_eq!(
            look_after(&format!("\x1B[{value}m")),
            Look::default().with(attribute),
            "{value}"
        );
    }
}

#[test]
fn each_underline_is_set_by_its_values() {
    for (value, underline) in [
        ("4", Underline::Straight),
        ("4:1", Underline::Straight),
        ("4:2", Underline::Double),
        ("21", Underline::Double),
        ("4:3", Underline::Curly),
        ("4:4", Underline::Dotted),
        ("4:5", Underline::Dashed),
    ] {
        let mut look = Look::default();
        look.underline = underline;
        assert_eq!(look_after(&format!("\x1B[{value}m")), look, "{value}");
    }
}

#[test]
fn each_of_the_16_colors_is_set_by_its_value() {
    for number in 0..8 {
        let mut text = Look::default();
        text.text = Color::OfThePalette(number);
        assert_eq!(look_after(&format!("\x1B[3{number}m")), text);
        let mut bright_text = Look::default();
        bright_text.text = Color::OfThePalette(number + 8);
        assert_eq!(look_after(&format!("\x1B[9{number}m")), bright_text);
        let mut background = Look::default();
        background.background = Color::OfThePalette(number);
        assert_eq!(look_after(&format!("\x1B[4{number}m")), background);
        let mut bright_background = Look::default();
        bright_background.background = Color::OfThePalette(number + 8);
        assert_eq!(look_after(&format!("\x1B[10{number}m")), bright_background);
    }
}

#[test]
fn a_color_is_set_for_the_text_the_background_and_the_underline_in_each_way_to_write_it() {
    let of_the_palette = Color::OfThePalette(200);
    let direct = Color::Direct {
        red: 255,
        green: 128,
        blue: 0,
    };
    for (parts, color) in [
        (":5:200", of_the_palette),
        (";5;200", of_the_palette),
        (":2::255:128:0", direct),
        (":2:255:128:0", direct),
        (";2;255;128;0", direct),
    ] {
        let mut text = Look::default();
        text.text = color;
        assert_eq!(look_after(&format!("\x1B[38{parts}m")), text, "{parts}");
        let mut background = Look::default();
        background.background = color;
        assert_eq!(
            look_after(&format!("\x1B[48{parts}m")),
            background,
            "{parts}"
        );
        let mut underline = Look::default();
        underline.color_of_the_underline = color;
        assert_eq!(
            look_after(&format!("\x1B[58{parts}m")),
            underline,
            "{parts}"
        );
    }
}

#[test]
fn each_value_that_ends_an_attribute_takes_it_away_alone() {
    let every = look_after(&format!("\x1B[{EVERY_LOOK}m"));
    for (value, attribute) in [
        (23, Attribute::Italic),
        (25, Attribute::Blinking),
        (27, Attribute::Reversed),
        (28, Attribute::Hidden),
        (29, Attribute::StruckOut),
        (55, Attribute::Overlined),
    ] {
        assert!(every.has(attribute));
        assert_eq!(
            look_after(&format!("\x1B[{EVERY_LOOK};{value}m")),
            every.without(attribute),
            "{value}"
        );
    }
    assert_eq!(
        look_after(&format!("\x1B[{EVERY_LOOK};22m")),
        every.without(Attribute::Bold).without(Attribute::Faint)
    );
}

#[test]
fn each_value_that_ends_an_underline_or_a_color_takes_it_away_alone() {
    let every = look_after(&format!("\x1B[{EVERY_LOOK}m"));
    let ends: [(&str, End); 5] = [
        ("24", |look| look.underline = Underline::None),
        ("4:0", |look| look.underline = Underline::None),
        ("39", |look| look.text = Color::Default),
        ("49", |look| look.background = Color::Default),
        ("59", |look| look.color_of_the_underline = Color::Default),
    ];
    for (value, end) in ends {
        let mut look = every;
        end(&mut look);
        assert_ne!(look, every);
        assert_eq!(
            look_after(&format!("\x1B[{EVERY_LOOK};{value}m")),
            look,
            "{value}"
        );
    }
}

#[test]
fn zero_and_nothing_give_the_default_look() {
    for end in ["\x1B[0m", "\x1B[m"] {
        assert_eq!(
            look_after(&format!("\x1B[{EVERY_LOOK}m{end}")),
            Look::default(),
            "{end:?}"
        );
    }
}

#[test]
fn an_unknown_value_between_two_known_ones_is_skipped_alone() {
    let mut bold_and_red = Look::default().with(Attribute::Bold);
    bold_and_red.text = Color::OfThePalette(1);
    for unknown in ["77", "7:1", "4:9", "38:9:1"] {
        assert_eq!(
            look_after(&format!("\x1B[1;{unknown};31m")),
            bold_and_red,
            "{unknown}"
        );
    }
}

#[test]
fn a_faulty_color_is_skipped_with_all_its_parts() {
    let bold = Look::default().with(Attribute::Bold);
    for faulty in [
        "38;2;10;20",
        "38;2;300;4;4",
        "38;2;4;300;4",
        "38;2;4;4;300",
        "48;2;300;4;4;58;2;300;4;4;38;5;256",
        "38;5",
        "38",
        "38:5:256",
        "38:2:1:2",
        "38:2::300:4:4",
    ] {
        assert_eq!(look_after(&format!("\x1B[1;{faulty}m")), bold, "{faulty}");
    }
}

#[test]
fn a_colon_without_a_value_gives_the_default_look() {
    assert_eq!(look_after("\x1B[58:4:m"), Look::default());
}

#[test]
fn a_value_after_a_color_takes_effect() {
    let mut look = Look::default();
    look.text = Color::OfThePalette(200);
    look.underline = Underline::Straight;
    assert_eq!(look_after("\x1B[38;5;200;4m"), look);
    assert_eq!(look_after("\x1B[38:5:200;4m"), look);
}

#[test]
fn looks_that_nothing_uses_any_more_make_room() {
    let mut terminal = terminal_of(80, 24);
    for number in 1..=100_000 {
        terminal.take(b"\r");
        terminal.take(letter_in_the_color(number).as_bytes());
    }
    assert_eq!(look_at(&terminal, 1, 1).text, color_of_a_number(100_000));
}

#[test]
fn each_letter_on_the_screen_has_its_color_after_more_colors_than_looks_went_by() {
    let mut terminal = terminal_of(20, 24);
    for line in 0..20_000 {
        terminal.take(b"\r\n");
        for letter in 0..20 {
            terminal.take(letter_in_the_color(1 + line * 20 + letter).as_bytes());
        }
    }
    let first_on_the_screen = 1 + (20_000 - 24) * 20;
    assert_eq!(
        count_of_letters_with_their_own_color(&terminal, first_on_the_screen),
        24 * 20
    );
}

#[test]
fn letters_that_are_written_after_the_looks_were_used_up_have_the_default_look() {
    let mut terminal = terminal_of(1_000, 100);
    for number in 1..=100_000 {
        terminal.take(letter_in_the_color(number).as_bytes());
    }
    assert_eq!(count_of_letters_with_their_own_color(&terminal, 1), 65_534);
    assert_eq!(look_at(&terminal, 66, 534).text, color_of_a_number(65_534));
    assert_eq!(look_at(&terminal, 66, 535), Look::default());
    assert_eq!(look_at(&terminal, 100, 1_000), Look::default());
    assert_eq!(row_of(&terminal, 100), "x".repeat(1_000));
}

#[test]
fn a_look_that_is_written_over_makes_room_when_every_look_was_used() {
    let mut terminal = terminal_of(1_000, 100);
    for number in 1..=65_535 {
        terminal.take(letter_in_the_color(number).as_bytes());
    }
    terminal.take(b"\x1B[H");
    terminal.take(letter_in_the_color(70_000).as_bytes());
    terminal.take(letter_in_the_color(70_001).as_bytes());
    assert_eq!(look_at(&terminal, 1, 1).text, color_of_a_number(70_000));
    assert_eq!(look_at(&terminal, 1, 2).text, color_of_a_number(70_001));
    assert_eq!(look_at(&terminal, 1, 3).text, color_of_a_number(3));
}

#[test]
fn one_look_in_many_cells_counts_once() {
    let text = format!("\x1B[31m{}\x1B[32mx", "x".repeat(99_999));
    let terminal = after((1_000, 100), &text);
    for (row, column) in [(1, 1), (50, 500), (100, 999)] {
        assert_eq!(
            look_at(&terminal, row, column).text,
            Color::OfThePalette(1),
            "{row}, {column}"
        );
    }
    assert_eq!(look_at(&terminal, 100, 1_000).text, Color::OfThePalette(2));
}

#[test]
fn the_looks_of_both_screens_are_counted_together() {
    let mut terminal = terminal_of(1_000, 100);
    for number in 1..=40_000 {
        terminal.take(letter_in_the_color(number).as_bytes());
    }
    terminal.take(b"\x1B[m\x1B[?1049h\x1B[H");
    for number in 40_001..=80_000 {
        terminal.take(letter_in_the_color(number).as_bytes());
    }
    let on_the_alternate_screen = count_of_letters_with_their_own_color(&terminal, 40_001);
    assert_eq!(on_the_alternate_screen, 25_534);
    terminal.take(b"\x1B[?1049l");
    assert_eq!(count_of_letters_with_their_own_color(&terminal, 1), 40_000);
}
