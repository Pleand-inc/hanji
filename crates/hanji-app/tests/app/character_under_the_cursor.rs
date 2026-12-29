#![cfg(test)]

use hanji_app::drawing::scene::Situation;
use hanji_app::drawing::screen::{Cursor, Row, ScreenPart};
use hanji_app::drawing::terminal::{Selection, ShownTerminal};
use hanji_configuration::description::CursorShape;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::{Clusters, CursorForm, Item, LineKind};
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_configuration::terminal::look::{Attribute, ColorOfACell, Look, Underline};

use crate::world::{
    CURSOR, TEXT, add_letters, clusters, colors, cursor_at, letters_in, lines_in, part_of, point,
    situation, terminal_of,
};

const UNDER_THE_CURSOR: Rgb = Rgb::new(16, 16, 16);
const SELECTED_TEXT: Rgb = Rgb::new(254, 254, 254);

fn described_with(colors: Colors) -> Situation {
    Situation {
        colors,
        ..situation()
    }
}

fn with_a_color_under_the_cursor() -> Situation {
    described_with(Colors {
        cursor_text: Some(UNDER_THE_CURSOR),
        ..colors()
    })
}

fn red() -> Look {
    Look {
        text: ColorOfACell::OfThePalette(1),
        ..Look::default()
    }
}

fn a_letter_in(look: Look, cursor: Cursor) -> ShownTerminal {
    let mut row = Row::default();
    add_letters(&mut row, look, "a");
    add_letters(&mut row, Look::default(), " ");
    let part = part_of(80, vec![row]);
    terminal_of(ScreenPart { cursor, ..part })
}

fn letter_in_the_block(items: &[Item]) -> Vec<(Clusters, Color)> {
    let block = Item::Cursor {
        point: point(0, 0),
        cells: 1,
        form: CursorForm::Block,
        color: CURSOR.opaque(),
    };
    let place = items.iter().position(|item| *item == block).unwrap();
    let over_the_block = &items[place + 1..];
    assert_eq!(lines_in(over_the_block), []);
    letters_in(over_the_block)
}

fn the_letter_in(color: Rgb) -> [(Clusters, Color); 1] {
    [(clusters(&[(0, 1, "a")]), color.opaque())]
}

#[test]
fn a_letter_in_each_color_has_the_one_for_it_while_the_block_stands_on_it() {
    let situation = with_a_color_under_the_cursor();
    for (look, its_own) in [(Look::default(), TEXT), (red(), colors().named[1])] {
        let under_the_block = a_letter_in(look, cursor_at(0)).items(&situation);
        assert_eq!(
            letter_in_the_block(&under_the_block),
            the_letter_in(UNDER_THE_CURSOR)
        );

        let beside_the_block = a_letter_in(look, cursor_at(1)).items(&situation);
        assert_eq!(letters_in(&beside_the_block)[..1], the_letter_in(its_own));
    }
}

#[test]
fn a_letter_without_a_color_for_it_has_the_farther_one_of_its_text_and_its_background() {
    let dark = Rgb::new(0x10, 0x10, 0x10);
    let cursor = Rgb::new(0xdd, 0xdd, 0xdd);
    for (text, background) in [(cursor, dark), (dark, Rgb::new(0xfa, 0xfa, 0xfa))] {
        let situation = described_with(Colors {
            text,
            background,
            cursor,
            ..colors()
        });
        let items = a_letter_in(Look::default(), cursor_at(0)).items(&situation);
        let last = letters_in(&items).pop();
        assert_eq!(last.as_slice(), the_letter_in(dark), "{text:?}");
    }
}

#[test]
fn a_block_covers_each_line_of_its_letter() {
    let underlined = Look {
        underline: Underline::Straight,
        ..red()
    };
    let underlined_in_green = Look {
        color_of_the_underline: ColorOfACell::OfThePalette(2),
        ..underlined
    };
    let [_, red_line, green_line, ..] = colors().named.map(Rgb::opaque);
    for (look, line) in [
        (underlined, (LineKind::Straight, 1, red_line)),
        (
            red().with(Attribute::StruckOut),
            (LineKind::ThroughTheLetters, 1, red_line),
        ),
        (
            red().with(Attribute::Overlined),
            (LineKind::AboveTheLetters, 1, red_line),
        ),
        (underlined_in_green, (LineKind::Straight, 1, green_line)),
    ] {
        for situation in [with_a_color_under_the_cursor(), situation()] {
            let under_the_block = a_letter_in(look, cursor_at(0)).items(&situation);
            assert_eq!(letter_in_the_block(&under_the_block).len(), 1);

            let beside_the_block = a_letter_in(look, cursor_at(1)).items(&situation);
            assert_eq!(lines_in(&beside_the_block), [line]);
        }
    }
}

#[test]
fn hidden_text_stays_hidden_under_the_block() {
    let hidden = Look::default().with(Attribute::Hidden);

    let items = a_letter_in(hidden, cursor_at(0)).items(&with_a_color_under_the_cursor());

    assert_eq!(letter_in_the_block(&items), []);
    assert_eq!(letters_in(&items), []);
}

#[test]
fn a_letter_keeps_its_color_under_each_other_form() {
    let with_the_keys = with_a_color_under_the_cursor();
    let without_the_keys = Situation {
        is_active: false,
        ..with_the_keys
    };
    for (shape, situation) in [
        (CursorShape::Bar, with_the_keys),
        (CursorShape::Underline, with_the_keys),
        (CursorShape::Block, without_the_keys),
    ] {
        let cursor = Cursor {
            shape: Some(shape),
            ..cursor_at(0)
        };
        let items = a_letter_in(red(), cursor).items(&situation);
        assert_eq!(letters_in(&items), the_letter_in(colors().named[1]));
    }
}

#[test]
fn a_letter_under_the_block_in_a_selection_has_the_color_for_it() {
    let situation = described_with(Colors {
        cursor_text: Some(UNDER_THE_CURSOR),
        selection_text: Some(SELECTED_TEXT),
        ..colors()
    });
    let mut row = Row::default();
    add_letters(&mut row, Look::default(), "ab");
    let part = part_of(80, vec![row]);
    let terminal = ShownTerminal {
        selection: Some(Selection {
            start: CellPlace { row: 0, column: 0 },
            end: CellPlace { row: 0, column: 2 },
        }),
        ..terminal_of(ScreenPart {
            cursor: cursor_at(0),
            ..part
        })
    };

    let items = terminal.items(&situation);

    let word = clusters(&[(0, 1, "a"), (1, 1, "b")]);
    assert_eq!(letters_in(&items)[0], (word, SELECTED_TEXT.opaque()));
    assert_eq!(letter_in_the_block(&items), the_letter_in(UNDER_THE_CURSOR));
}
