use hanji_app::drawing::grid::Grid;
use hanji_app::drawing::screen::{Cursor, Dimensions, ScreenPart};
use hanji_app::drawing::terminal::ShownTerminal;
use hanji_configuration::pipe::elements::{CellPlace, ElementKind, TextOfATerminal};
use hanji_configuration::pipe::picture::{Clusters, Item};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::Metrics;

use crate::world::{CELL, clusters, composing, metrics, part_of, row_of, situation, terminal_of};

const ROOM_OF_4_BY_2: Area = Area {
    x: 100.0,
    y: 50.0,
    width: 40.0,
    height: 40.0,
};

fn shown_in_a_small_room(columns: u16, rows: &[&str], cursor: CellPlace) -> ShownTerminal {
    let part = part_of(columns, rows.iter().map(|text| row_of(text)).collect());
    ShownTerminal {
        area: ROOM_OF_4_BY_2,
        ..terminal_of(ScreenPart {
            cursor: Cursor {
                place: cursor,
                is_hidden: true,
                ..Cursor::default()
            },
            ..part
        })
    }
}

fn first_letters(terminal: &ShownTerminal) -> Vec<(Point, Clusters)> {
    terminal
        .items(&situation())
        .into_iter()
        .filter_map(|item| {
            if let Item::Cells {
                point, clusters, ..
            } = item
            {
                Some((point, clusters))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_smaller_screen_is_drawn_from_the_upper_left_of_its_region() {
    let terminal = shown_in_a_small_room(2, &["ab"], CellPlace::default());
    assert_eq!(
        first_letters(&terminal),
        [(
            Point { x: 100.0, y: 50.0 },
            clusters(&[(0, 1, "a"), (1, 1, "b")])
        )]
    );
}

#[test]
fn of_a_wider_screen_the_columns_with_the_cursor_are_drawn() {
    let cursor = CellPlace { row: 0, column: 5 };
    let terminal = shown_in_a_small_room(8, &["abcdefgh"], cursor);
    let shown = clusters(&[(2, 1, "c"), (3, 1, "d"), (4, 1, "e"), (5, 1, "f")]);
    assert_eq!(
        first_letters(&terminal),
        [(Point { x: 80.0, y: 50.0 }, shown)]
    );
}

#[test]
fn a_composition_moves_the_drawn_columns_as_far_as_its_end_needs() {
    let letters = "a".repeat(200);
    let cursor = CellPlace {
        row: 0,
        column: 149,
    };
    let terminal = ShownTerminal {
        area: Area {
            width: 1_000.0,
            ..ROOM_OF_4_BY_2
        },
        ..shown_in_a_small_room(200, &[&letters], cursor)
    };

    let shown = first_letters(&composing(terminal, &[(2, "한"), (2, "글")]));

    let columns_54_to_153: Vec<(u16, u8, &str)> =
        (53..153).map(|before| (before, 1, "a")).collect();
    let under_the_last_four = Point {
        x: 100.0 + 96.0 * CELL.width,
        y: 50.0,
    };
    let of_the_first_column = Point {
        x: 100.0 - 53.0 * CELL.width,
        y: 50.0,
    };
    assert_eq!(
        shown,
        [
            (of_the_first_column, clusters(&columns_54_to_153)),
            (under_the_last_four, clusters(&[(0, 2, "한"), (2, 2, "글")])),
        ]
    );
}

#[test]
fn of_a_taller_screen_the_rows_with_the_cursor_are_drawn() {
    let cursor = CellPlace { row: 2, column: 0 };
    let terminal = shown_in_a_small_room(4, &["a", "b", "c", "d"], cursor);
    assert_eq!(
        first_letters(&terminal),
        [
            (Point { x: 100.0, y: 50.0 }, clusters(&[(0, 1, "b")])),
            (Point { x: 100.0, y: 70.0 }, clusters(&[(0, 1, "c")])),
        ]
    );
}

#[test]
fn the_items_of_a_terminal_are_cut_at_its_region() {
    let terminal = shown_in_a_small_room(4, &["a"], CellPlace::default());
    let items = terminal.items(&situation());
    assert_eq!(items.first(), Some(&Item::Clip(ROOM_OF_4_BY_2)));
    let is_an_end = |item: &&Item| **item == Item::EndOfTheClip;
    assert_eq!(items.iter().filter(is_an_end).count(), 1);
}

#[test]
fn the_text_of_a_terminal_holds_the_shown_rows_without_the_blanks_at_their_end() {
    let cursor = CellPlace { row: 2, column: 5 };
    let rows = ["", "ab  ", "x abcd  "];
    let element = shown_in_a_small_room(8, &rows, cursor).element(&situation());
    let expected = TextOfATerminal {
        cell: CELL,
        is_focused: true,
        start: CellPlace { row: 1, column: 3 },
        end: CellPlace { row: 1, column: 3 },
        rows: vec![
            Clusters::default(),
            clusters(&[(0, 1, "a"), (1, 1, "b"), (2, 1, "c"), (3, 1, "d")]),
        ],
    };
    assert_eq!(element.label, "정산");
    assert_eq!(element.kind, ElementKind::Terminal(expected));
}

#[test]
fn a_room_counts_the_whole_cells_of_a_region_up_to_its_limits() {
    let grid = Grid::at_the_scale(2.0, &metrics(1)).unwrap();
    let regions = [
        ((809.0, 619.0), (80, 30)),
        ((810.0, 620.0), (81, 31)),
        ((9.0, 19.0), (0, 0)),
        ((11_000.0, 11_000.0), (1_000, 500)),
    ];
    for ((width, height), (columns, rows)) in regions {
        let room = grid.room_in(Area::at_the_origin(Size { width, height }));
        assert_eq!(room.dimensions, Dimensions { columns, rows });
        assert_eq!(room.width_of_a_cell_in_pixels, 20);
        assert_eq!(room.height_of_a_cell_in_pixels, 40);
    }
}

#[test]
fn a_margin_is_left_out_where_fewer_than_20_columns_would_stand_beside_it() {
    let grid = Grid::at_the_scale(2.0, &metrics(1)).unwrap();
    let grid = grid.with_a_margin_of(8.0);
    for (width, columns, x) in [(215.0, 21, 100.0), (216.0, 20, 108.0), (316.0, 30, 108.0)] {
        let place = Area {
            width,
            ..ROOM_OF_4_BY_2
        };
        assert_eq!(
            grid.room_in(place).dimensions,
            Dimensions { columns, rows: 2 }
        );
        assert_eq!(grid.corner_of_the_cells_in(place), Point { x, y: 50.0 });
    }
}

#[test]
fn cells_of_another_scale_or_without_a_size_give_no_grid() {
    assert_eq!(Grid::at_the_scale(1.0, &metrics(1)), None);
    let without_a_size = Metrics {
        cell: Size {
            width: 0.0,
            height: 0.0,
        },
        width_in_pixels: 0,
        height_in_pixels: 0,
        ..metrics(1)
    };
    assert_eq!(Grid::at_the_scale(2.0, &without_a_size), None);
}

#[test]
fn a_region_between_two_pixels_is_moved_to_a_whole_one() {
    let terminal = ShownTerminal {
        area: Area {
            x: 100.2,
            y: 50.3,
            ..ROOM_OF_4_BY_2
        },
        ..shown_in_a_small_room(4, &["a"], CellPlace::default())
    };
    let (point, _) = first_letters(&terminal).remove(0);
    assert_eq!(point, Point { x: 100.0, y: 50.5 });
}
