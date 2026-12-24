use hanji_engine::terminal::{
    Attribute, Color, Kind, Look, Place, ReadCell, ScreenInUse, Underline,
};

use crate::moment::{EndOfARow, Moment, Standing, Writer};
use crate::stand_ins::Character;

pub const NEXT_CHARACTER_IN_THE_SET_OF_LETTERS: &str = "\x1BN";
pub const SEQUENCE_THAT_TURNS_THE_JOINING_ON: &str = "\x1B[?2027h";
pub const SEQUENCE_THAT_TURNS_THE_JOINING_OFF: &str = "\x1B[?2027l";
const CHARACTER_OF_TWO_CELLS: &str = "\u{231A}";
const SELECTOR_THAT_MAKES_IT_NARROWER: &str = "\u{FE0E}";
const ONE_COLUMN_ON: &str = "\x1B[C";
pub const ONE_CELL_ERASED: &str = "\x1B[X";

const VALUES_OF_THE_ATTRIBUTES: [(Attribute, &str); 8] = [
    (Attribute::Bold, ";1"),
    (Attribute::Faint, ";2"),
    (Attribute::Italic, ";3"),
    (Attribute::Blinking, ";5"),
    (Attribute::Reversed, ";7"),
    (Attribute::Hidden, ";8"),
    (Attribute::StruckOut, ";9"),
    (Attribute::Overlined, ";53"),
];

#[must_use]
pub fn look_as_a_sequence(look: Look) -> String {
    let attributes = VALUES_OF_THE_ATTRIBUTES
        .iter()
        .filter(|(attribute, _)| look.has(*attribute))
        .map(|(_, value)| *value)
        .collect::<String>();
    let underline = match look.underline {
        Underline::None => "",
        Underline::Straight => ";4",
        Underline::Double => ";4:2",
        Underline::Curly => ";4:3",
        Underline::Dotted => ";4:4",
        Underline::Dashed => ";4:5",
    };
    let colors = [
        (38, look.text),
        (48, look.background),
        (58, look.color_of_the_underline),
    ]
    .map(|(paint, color)| match color {
        Color::Default => String::new(),
        Color::OfThePalette(number) => format!(";{paint}:5:{number}"),
        Color::Direct { red, green, blue } => format!(";{paint}:2::{red}:{green}:{blue}"),
    });
    format!("\x1B[0{attributes}{underline}{}m", colors.concat())
}

pub fn write_again(moment: &mut Moment, cell: &ReadCell) -> String {
    let look = look_as_a_sequence(cell.look);
    if cell.points.as_slice().is_empty() {
        return look;
    }
    let text = moment.text_that_shows(&Character::of(cell));
    moment.trail.last_writer_to_the_reference = Writer::Comparison;
    [&look, NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, &text].concat()
}

#[must_use]
pub fn has_only_a_background(look: Look) -> bool {
    let mut background = Look::default();
    background.background = look.background;
    background == look
}

pub fn empty_cell_behind_a_character(moment: &mut Moment, look: Look) -> String {
    let sequence = look_as_a_sequence(look);
    moment.trail.last_writer_to_the_reference = Writer::Comparison;
    if look.background == Color::Default {
        let (wrapping, not_wrapping) = if moment.trail.printing.wraps {
            ("", "")
        } else {
            ("\x1B[?7h", "\x1B[?7l")
        };
        return [
            &sequence,
            SEQUENCE_THAT_TURNS_THE_JOINING_OFF,
            NEXT_CHARACTER_IN_THE_SET_OF_LETTERS,
            wrapping,
            CHARACTER_OF_TWO_CELLS,
            SEQUENCE_THAT_TURNS_THE_JOINING_ON,
            SELECTOR_THAT_MAKES_IT_NARROWER,
            not_wrapping,
            moment.trail.way_of_joining(),
        ]
        .concat();
    }
    let ends_its_line = moment.after.end_of_its_row == EndOfARow::OfItsLine;
    let cell = if has_only_a_background(look) && ends_its_line {
        ONE_CELL_ERASED.to_owned()
    } else {
        let empty = moment.stand_ins.stand_in_for(&Character {
            text: String::new(),
            kind: Kind::Empty,
        });
        [NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, &empty].concat()
    };
    [ONE_COLUMN_ON, &sequence, &cell].concat()
}

pub fn wrap_made_pending_again(moment: &mut Moment, standing: &Standing) -> String {
    if !standing.is_a_wrap_pending {
        return String::new();
    }
    let Some(cell) = standing.before_the_cursor else {
        let stays_in_a_gap = moment.after.end_of_its_row == EndOfARow::GoesOnBehindAGap;
        return if stays_in_a_gap && can_be_made_pending_beside_the_cell(standing) {
            wrap_made_pending_beside_the_cell(moment, standing)
        } else {
            wrap_pending_on_an_empty_cell(moment, standing)
        };
    };
    let back = if standing.wide_character_before_the_cursor() {
        "\x08"
    } else {
        ""
    };
    let written = write_again(moment, &cell);
    format!("{back}{written}\x1B[{}m", moment.look_in_use)
}

fn can_be_made_pending_beside_the_cell(standing: &Standing) -> bool {
    standing.screen == ScreenInUse::Main && standing.margins_hold_every_row()
}

fn wrap_made_pending_beside_the_cell(moment: &mut Moment, standing: &Standing) -> String {
    moment.trail.last_writer_to_the_reference = Writer::Comparison;
    format!(
        "\x1B[?47hx\x1B[m\x1B[{}S\x1B[?47l\x1B[{}m",
        standing.size.rows, moment.look_in_use
    )
}

pub fn wrap_pending_on_an_empty_cell(moment: &mut Moment, standing: &Standing) -> String {
    moment.trail.last_writer_to_the_reference = Writer::Comparison;
    let look_in_use = moment.look_in_use.clone();
    let cell = standing.under_the_cursor;
    let look = cell.map_or_else(String::new, |cell| look_as_a_sequence(cell.look));
    let is_as_an_erasure_leaves_it = cell.is_none_or(|cell| has_only_a_background(cell.look));
    if can_be_made_pending_beside_the_cell(standing) && is_as_an_erasure_leaves_it {
        let pending = wrap_made_pending_beside_the_cell(moment, standing);
        return [&look, ONE_CELL_ERASED, &pending].concat();
    }
    let empty = moment.stand_ins.stand_in_for(&Character {
        text: String::new(),
        kind: Kind::Empty,
    });
    format!("{look}{NEXT_CHARACTER_IN_THE_SET_OF_LETTERS}{empty}\x1B[{look_in_use}m")
}

#[must_use]
pub fn to_the_place(place: Place) -> String {
    format!("\x1B[{};{}H", place.row + 1, place.column + 1)
}

#[cfg(test)]
mod tests {
    use super::{look_as_a_sequence, wrap_made_pending_again};
    use crate::moment::{EndOfARow, Moment};
    use hanji_engine::terminal::{Place, Size, Terminal};

    fn look_after(bytes: &[u8]) -> hanji_engine::terminal::Look {
        let mut terminal = Terminal::new(Size {
            columns: 4,
            rows: 1,
        })
        .unwrap();
        terminal.take(bytes);
        terminal.take(b"x");
        terminal.cell(Place { row: 0, column: 0 }).unwrap().look
    }

    #[test]
    fn a_wrap_is_made_pending_beside_a_gap_on_the_main_screen_with_every_row_in_the_margins() {
        let ends_in_a_gap = " \x1B[41mxyz\n\r\n\u{D55C}\u{AE00}\u{AC00}a\x1B[2T";
        for (start, is_made_beside_it) in
            [("", true), ("\x1B[?47h", false), ("\x1B[2;7r\x1B[H", false)]
        {
            let mut terminal = Terminal::new(Size {
                columns: 3,
                rows: 7,
            })
            .unwrap();
            terminal.take([start, ends_in_a_gap].concat().as_bytes());
            let mut moment = Moment::at_the_start_of(&terminal).unwrap();
            let standing = moment.after;
            assert_eq!(standing.end_of_its_row, EndOfARow::GoesOnBehindAGap);
            let made = wrap_made_pending_again(&mut moment, &standing);
            assert_eq!(made.contains("\x1B[?47h"), is_made_beside_it, "{start:?}");
        }
    }

    #[test]
    fn the_sequence_of_a_look_gives_the_look() {
        for values in [
            "0",
            "1;2;3;5;7;8;9;53",
            "4",
            "4:2",
            "4:3",
            "4:4",
            "4:5",
            "31;104",
            "38;5;200;58;5;9",
            "48;2;1;2;3",
        ] {
            let look = look_after(format!("\x1B[{values}m").as_bytes());
            assert_eq!(look_after(look_as_a_sequence(look).as_bytes()), look);
        }
    }
}
