#![cfg(test)]

use hanji_app::drawing::scene::Situation;
use hanji_app::drawing::screen::Row;
use hanji_app::drawing::terminal::{Selection, ShownTerminal};
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::LineKind;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_configuration::terminal::look::{Attribute, ColorOfACell, Look, Underline};

use crate::world::{
    SELECTION, TEXT, add_letters, cells, clusters, colors, fills_in, letters_in, lines_in,
    situation, terminal_with_a_row,
};

const SELECTED_TEXT: Rgb = Rgb::new(254, 254, 254);

fn with_a_color_for_selected_text() -> Situation {
    Situation {
        colors: Colors {
            selection_text: Some(SELECTED_TEXT),
            ..colors()
        },
        ..situation()
    }
}

fn red() -> Look {
    Look {
        text: ColorOfACell::OfThePalette(1),
        ..Look::default()
    }
}

fn color_of_red() -> Color {
    colors().named[1].opaque()
}

fn with(attribute: Attribute) -> Look {
    Look::default().with(attribute)
}

fn letters_from(start: u16, end: u16) -> Selection {
    let [start, end] = [start, end].map(|column| CellPlace { row: 0, column });
    Selection { start, end }
}

fn terminal_with_a_letter_in(looks: &[Look]) -> ShownTerminal {
    let mut row = Row::default();
    for look in looks {
        add_letters(&mut row, *look, "a");
    }
    terminal_with_a_row(row)
}

fn selected(looks: &[Look]) -> ShownTerminal {
    ShownTerminal {
        selection: Some(letters_from(0, 80)),
        ..terminal_with_a_letter_in(looks)
    }
}

#[test]
fn text_in_each_color_has_the_one_for_selected_text_until_the_selection_ends() {
    let looks = [
        Look::default(),
        red(),
        with(Attribute::Reversed),
        with(Attribute::Bold),
    ];
    let with_the_color = with_a_color_for_selected_text();

    let items = selected(&looks).items(&with_the_color);

    assert_eq!(fills_in(&items), [(cells(0, 0, 4), SELECTION.opaque())]);
    let plain = clusters(&[(0, 1, "a"), (1, 1, "a"), (2, 1, "a")]);
    let bold = clusters(&[(3, 1, "a")]);
    assert_eq!(
        letters_in(&items),
        [plain, bold].map(|letters| (letters, SELECTED_TEXT.opaque()))
    );
    let without_a_selection = terminal_with_a_letter_in(&looks);
    assert_eq!(
        without_a_selection.items(&with_the_color),
        without_a_selection.items(&situation())
    );
}

#[test]
fn selected_text_and_the_current_match_keep_their_colors_without_one_for_selected_text() {
    let looks = [Look::default(), red()];
    let in_a_search = ShownTerminal {
        current_match: Some(letters_from(0, 80)),
        ..terminal_with_a_letter_in(&looks)
    };
    for terminal in [selected(&looks), in_a_search] {
        let items = terminal.items(&situation());
        assert_eq!(fills_in(&items), [(cells(0, 0, 2), SELECTION.opaque())]);
        assert_eq!(
            letters_in(&items),
            [
                (clusters(&[(0, 1, "a")]), TEXT.opaque()),
                (clusters(&[(1, 1, "a")]), color_of_red()),
            ]
        );
    }
}

#[test]
fn faint_text_in_a_selection_is_paler_than_the_other_text_there() {
    let terminal = selected(&[Look::default(), with(Attribute::Faint)]);

    let letters = letters_in(&terminal.items(&with_a_color_for_selected_text()));

    let paler = SELECTED_TEXT.halfway_to(SELECTION);
    assert_eq!(
        letters,
        [
            (clusters(&[(0, 1, "a")]), SELECTED_TEXT.opaque()),
            (clusters(&[(1, 1, "a")]), paler.opaque()),
        ]
    );
}

#[test]
fn a_line_has_the_color_of_its_selected_letter_and_an_underline_in_a_color_keeps_it() {
    let underlined = Look {
        underline: Underline::Straight,
        ..red()
    };
    let underlined_in_green = Look {
        color_of_the_underline: ColorOfACell::OfThePalette(2),
        ..underlined
    };
    let green = colors().named[2];
    for (look, kind, color) in [
        (underlined, LineKind::Straight, SELECTED_TEXT),
        (
            red().with(Attribute::StruckOut),
            LineKind::ThroughTheLetters,
            SELECTED_TEXT,
        ),
        (
            red().with(Attribute::Overlined),
            LineKind::AboveTheLetters,
            SELECTED_TEXT,
        ),
        (underlined_in_green, LineKind::Straight, green),
    ] {
        let items = selected(&[look]).items(&with_a_color_for_selected_text());
        assert_eq!(lines_in(&items), [(kind, 1, color.opaque())]);
        assert_eq!(
            letters_in(&items),
            [(clusters(&[(0, 1, "a")]), SELECTED_TEXT.opaque())]
        );
    }
}

#[test]
fn hidden_text_in_a_selection_has_no_letter() {
    let terminal = selected(&[with(Attribute::Hidden)]);

    let items = terminal.items(&with_a_color_for_selected_text());

    assert_eq!(fills_in(&items), [(cells(0, 0, 1), SELECTION.opaque())]);
    assert_eq!(letters_in(&items), []);
}

#[test]
fn the_current_match_has_the_color_for_selected_text_and_another_match_keeps_its_own() {
    let [first, second] = [letters_from(0, 1), letters_from(1, 2)];
    let terminal = ShownTerminal {
        matches: vec![first, second],
        current_match: Some(second),
        ..terminal_with_a_letter_in(&[red(), red()])
    };

    let items = terminal.items(&with_a_color_for_selected_text());

    assert_eq!(fills_in(&items), [(cells(1, 0, 1), SELECTION.opaque())]);
    assert_eq!(
        letters_in(&items),
        [
            (clusters(&[(0, 1, "a")]), color_of_red()),
            (clusters(&[(1, 1, "a")]), SELECTED_TEXT.opaque()),
        ]
    );
}
