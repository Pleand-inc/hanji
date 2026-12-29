use hanji_app::drawing::scene::Situation;
use hanji_app::drawing::screen::{Kind, Row};
use hanji_app::drawing::terminal::Selection;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::{Item, LineKind};
use hanji_configuration::terminal::colors::Rgb;
use hanji_configuration::terminal::look::{Attribute, ColorOfACell, Look, Underline};

use crate::world::{
    BACKGROUND, SELECTION, TEXT, add_letters, cells, clusters, colors, fills_in, letters_in,
    lines_in, row_of, situation, terminal_with_a_row,
};

const DIRECT: ColorOfACell = ColorOfACell::Direct {
    red: 18,
    green: 52,
    blue: 86,
};
const COLOR_OF_DIRECT: Rgb = Rgb::new(18, 52, 86);

fn items_of(look: Look, text: &str) -> Vec<Item> {
    let mut row = Row::default();
    add_letters(&mut row, look, text);
    terminal_with_a_row(row).items(&situation())
}

fn with(attribute: Attribute) -> Look {
    Look::default().with(attribute)
}

#[test]
fn a_character_is_drawn_in_the_cells_that_the_row_gives_it() {
    let mut row = row_of("a한b");
    let farmer = "\u{1F9D1}\u{200D}\u{1F33E}";
    row.push((Kind::OneCell, Look::default()), "e\u{301}");
    row.push((Kind::FirstOfTwo, Look::default()), farmer);
    row.push((Kind::SecondOfTwo, Look::default()), "");
    let expected = clusters(&[
        (0, 1, "a"),
        (1, 2, "한"),
        (3, 1, "b"),
        (4, 1, "e\u{301}"),
        (5, 2, farmer),
    ]);
    assert_eq!(
        letters_in(&terminal_with_a_row(row).items(&situation())),
        [(expected, TEXT.opaque())]
    );
}

#[test]
fn bold_and_italic_letters_name_their_face_and_keep_their_color() {
    let red = Look {
        text: ColorOfACell::OfThePalette(1),
        ..Look::default()
    };
    let looks = [
        (red, false, false),
        (red.with(Attribute::Bold), true, false),
        (red.with(Attribute::Italic), false, true),
        (
            red.with(Attribute::Bold).with(Attribute::Italic),
            true,
            true,
        ),
    ];
    for (look, expected_bold, expected_italic) in looks {
        let items = items_of(look, "a");
        assert!(items.iter().any(|item| {
            matches!(item, Item::Cells { is_bold, is_italic, color, .. }
                if *is_bold == expected_bold
                    && *is_italic == expected_italic
                    && *color == colors().named[1].opaque())
        }));
    }
}

#[test]
fn faint_text_is_halfway_to_its_background() {
    let faint = letters_in(&items_of(with(Attribute::Faint), "a"));
    let expected = TEXT.halfway_to(BACKGROUND).opaque();
    assert_eq!(faint, [(clusters(&[(0, 1, "a")]), expected)]);
}

#[test]
fn reversed_text_exchanges_the_colors_and_has_an_opaque_background() {
    let through = Situation {
        opacity: 0.78,
        ..situation()
    };
    let mut row = Row::default();
    add_letters(&mut row, with(Attribute::Reversed), "a");
    let items = terminal_with_a_row(row).items(&through);
    assert_eq!(fills_in(&items), [(cells(0, 0, 1), TEXT.opaque())]);
    assert_eq!(
        letters_in(&items),
        [(clusters(&[(0, 1, "a")]), BACKGROUND.opaque())]
    );
}

#[test]
fn hidden_text_has_no_letter() {
    assert_eq!(letters_in(&items_of(with(Attribute::Hidden), "a")), []);
}

#[test]
fn blinking_text_is_drawn_as_text_without_the_style() {
    assert_eq!(
        items_of(with(Attribute::Blinking), "a"),
        items_of(Look::default(), "a")
    );
}

#[test]
fn each_line_of_a_look_is_drawn_in_its_color() {
    let underlines = [
        (Underline::Straight, LineKind::Straight),
        (Underline::Double, LineKind::Double),
        (Underline::Curly, LineKind::Curly),
        (Underline::Dotted, LineKind::Dotted),
        (Underline::Dashed, LineKind::Dashed),
    ];
    for (underline, kind) in underlines {
        let look = Look {
            underline,
            color_of_the_underline: ColorOfACell::OfThePalette(1),
            ..Look::default()
        };
        let items = items_of(look, "ab");
        assert_eq!(lines_in(&items), [(kind, 2, colors().named[1].opaque())]);
        assert_eq!(
            letters_in(&items),
            [(clusters(&[(0, 1, "a"), (1, 1, "b")]), TEXT.opaque())]
        );
    }
    let through = lines_in(&items_of(with(Attribute::StruckOut), "a"));
    assert_eq!(through, [(LineKind::ThroughTheLetters, 1, TEXT.opaque())]);
    let above = lines_in(&items_of(with(Attribute::Overlined), "a"));
    assert_eq!(above, [(LineKind::AboveTheLetters, 1, TEXT.opaque())]);
}

#[test]
fn an_underline_without_a_color_has_that_of_its_text() {
    let look = Look {
        underline: Underline::Straight,
        text: DIRECT,
        ..Look::default()
    };
    assert_eq!(
        lines_in(&items_of(look, "a")),
        [(LineKind::Straight, 1, COLOR_OF_DIRECT.opaque())]
    );
}

#[test]
fn a_struck_out_and_underlined_letter_shows_both_lines() {
    let look = Look {
        underline: Underline::Straight,
        ..with(Attribute::StruckOut)
    };
    let kinds: Vec<LineKind> = lines_in(&items_of(look, "a"))
        .into_iter()
        .map(|(kind, ..)| kind)
        .collect();
    assert_eq!(kinds, [LineKind::Straight, LineKind::ThroughTheLetters]);
}

#[test]
fn a_direct_color_is_told_as_it_is_and_opaque() {
    let look = Look {
        text: DIRECT,
        background: DIRECT,
        ..Look::default()
    };
    let items = items_of(look, "a");
    assert_eq!(
        fills_in(&items),
        [(cells(0, 0, 1), COLOR_OF_DIRECT.opaque())]
    );
    assert_eq!(
        letters_in(&items),
        [(clusters(&[(0, 1, "a")]), COLOR_OF_DIRECT.opaque())]
    );
}

#[test]
fn the_colors_of_the_palette_are_the_named_ones_a_cube_and_greys() {
    let colors = colors();
    for (number, named) in (0..).zip(colors.named) {
        assert_eq!(colors.of(ColorOfACell::OfThePalette(number)), Some(named));
    }
    let others = [
        (16, Rgb::new(0, 0, 0)),
        (27, Rgb::new(0, 95, 255)),
        (110, Rgb::new(135, 175, 215)),
        (231, Rgb::new(255, 255, 255)),
        (232, Rgb::new(8, 8, 8)),
        (255, Rgb::new(238, 238, 238)),
    ];
    for (number, color) in others {
        assert_eq!(colors.of(ColorOfACell::OfThePalette(number)), Some(color));
    }
}

#[test]
fn a_cell_with_the_default_background_has_no_fill() {
    assert_eq!(fills_in(&items_of(Look::default(), "a")), []);
}

#[test]
fn selected_cells_have_the_color_of_the_selection() {
    let mut terminal = terminal_with_a_row(row_of("abcd"));
    terminal.selection = Some(Selection {
        start: CellPlace { row: 0, column: 1 },
        end: CellPlace { row: 0, column: 3 },
    });
    assert_eq!(
        fills_in(&terminal.items(&situation())),
        [(cells(1, 0, 2), SELECTION.opaque())]
    );
}

#[test]
fn each_match_has_a_line_under_it_and_the_current_one_the_color_of_the_selection() {
    let [first, second] = [0, 3].map(|column| Selection {
        start: CellPlace { row: 0, column },
        end: CellPlace {
            row: 0,
            column: column + 2,
        },
    });
    let mut terminal = terminal_with_a_row(row_of("ab ab"));
    terminal.matches = vec![first, second];
    terminal.current_match = Some(second);

    let items = terminal.items(&situation());

    assert_eq!(
        lines_in(&items),
        [(LineKind::Straight, 2, TEXT.opaque()); 2]
    );
    assert_eq!(fills_in(&items), [(cells(3, 0, 2), SELECTION.opaque())]);
}

#[test]
fn a_selection_takes_both_cells_of_a_wide_character() {
    let mut terminal = terminal_with_a_row(row_of("한한"));
    terminal.selection = Some(Selection {
        start: CellPlace { row: 0, column: 1 },
        end: CellPlace { row: 0, column: 3 },
    });
    assert_eq!(
        fills_in(&terminal.items(&situation())),
        [(cells(0, 0, 4), SELECTION.opaque())]
    );
}

#[test]
fn the_rows_of_a_lost_holder_are_halfway_to_the_background() {
    let mut terminal = terminal_with_a_row(row_of("a"));
    terminal.is_lost = true;
    assert_eq!(
        letters_in(&terminal.items(&situation())),
        [(
            clusters(&[(0, 1, "a")]),
            TEXT.halfway_to(BACKGROUND).opaque()
        )]
    );
}
