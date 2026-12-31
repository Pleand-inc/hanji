#![cfg(test)]

use hanji_configuration::pipe::picture::LineKind;
use hanji_configuration::pipe::shape::Size;
use hanji_window::cell::{Cell, FaceFacts, Fitting};
use hanji_window::lines::CellLines;

const FACTS: FaceFacts = FaceFacts {
    units_of_the_size: 1000,
    ascent: 900,
    descent: 200,
    gap: 100,
    advance: 610,
};
const CELL: Cell = Cell {
    width: 8,
    height: 32,
    baseline: 20,
};

fn rows_and_columns(kind: LineKind, cells: u16) -> Vec<[f32; 4]> {
    CellLines::of(CELL)
        .areas(kind, cells)
        .into_iter()
        .map(|area| [area.x, area.width, area.y, area.height])
        .collect()
}

#[test]
fn a_cell_is_whole_and_holds_a_line_of_the_font() {
    let cell = Cell {
        width: 6,
        height: 12,
        baseline: 10,
    };
    assert_eq!(FACTS.cell_at(10.0), cell);
    let height = FACTS.height_of_a_line_at(1.0);
    assert!((height - 1.2).abs() < 0.001);
}

#[test]
fn a_cell_of_the_smallest_font_still_has_a_width_and_a_height() {
    let cell = FaceFacts {
        ascent: 0,
        descent: 0,
        gap: 0,
        ..FACTS
    }
    .cell_at(0.1);
    assert_eq!((cell.width, cell.height), (1, 1));
}

#[test]
fn a_cell_that_is_measured_for_a_scale_is_whole_in_pixels_and_that_count_by_the_scale_in_points() {
    let cell = FACTS.cell_at(14.0 * 1.25);
    assert_eq!((cell.width, cell.height), (11, 21));
    let in_points = Size {
        width: 8.8,
        height: 16.8,
    };
    assert_eq!(cell.in_points(1.25), in_points);
}

fn fitting(width: f32, cells: u8, size: f32) -> [f32; 3] {
    let Fitting {
        scaling,
        offset,
        lowering,
    } = CELL.fitting((width, cells), size);
    [scaling, offset, lowering]
}

#[test]
fn a_letter_that_is_wider_than_its_cells_is_made_smaller_until_it_fits() {
    assert_eq!(fitting(16.0, 1, 16.0), [0.5, 0.0, 0.0]);
    assert_eq!(fitting(32.0, 2, 16.0), [0.5, 0.0, 0.0]);
}

#[test]
fn a_letter_that_has_the_width_of_its_cells_is_drawn_as_it_is() {
    for (width, cells) in [(8.0, 1), (9.0, 1), (16.0, 2), (17.0, 2)] {
        assert_eq!(fitting(width, cells, 16.0), [1.0, 0.0, 0.0], "{width}");
    }
}

#[test]
fn a_letter_of_one_cell_that_is_narrower_than_it_is_drawn_as_it_is() {
    for size in [16.0, 64.0] {
        assert_eq!(fitting(4.0, 1, size), [1.0, 0.0, 0.0], "{size}");
    }
}

#[test]
fn a_wide_letter_grows_until_it_fills_its_cells() {
    assert_eq!(fitting(12.8, 2, 16.0), [1.25, 0.0, 0.0]);
}

#[test]
fn a_wide_letter_grows_until_its_size_fills_the_row_and_stands_in_the_middle() {
    assert_eq!(fitting(8.0, 2, 25.6), [1.25, 3.0, 8.0]);
}

#[test]
fn a_wide_letter_moves_up_where_the_row_has_little_room_below_the_baseline() {
    let low = Cell {
        baseline: 31,
        ..CELL
    };
    let expected = Fitting {
        scaling: 1.25,
        offset: 3.0,
        lowering: -3.0,
    };
    assert_eq!(low.fitting((8.0, 2), 25.6), expected);
}

#[test]
fn a_wide_letter_of_a_size_that_is_higher_than_the_row_is_made_smaller() {
    assert_eq!(fitting(8.0, 2, 64.0), [0.5, 6.0, 8.0]);
}

#[test]
fn each_kind_of_line_has_its_place_in_the_cell() {
    let cases = [
        (LineKind::Straight, vec![[0.0, 16.0, 23.0, 2.0]]),
        (
            LineKind::Double,
            vec![[0.0, 16.0, 23.0, 2.0], [0.0, 16.0, 27.0, 2.0]],
        ),
        (
            LineKind::Dotted,
            vec![
                [0.0, 2.0, 23.0, 2.0],
                [4.0, 2.0, 23.0, 2.0],
                [8.0, 2.0, 23.0, 2.0],
                [12.0, 2.0, 23.0, 2.0],
            ],
        ),
        (
            LineKind::Dashed,
            vec![[0.0, 6.0, 23.0, 2.0], [8.0, 6.0, 23.0, 2.0]],
        ),
        (LineKind::ThroughTheLetters, vec![[0.0, 16.0, 14.0, 2.0]]),
        (LineKind::AboveTheLetters, vec![[0.0, 16.0, 0.0, 2.0]]),
        (LineKind::Curly, Vec::new()),
    ];
    for (kind, expected) in cases {
        assert_eq!(rows_and_columns(kind, 2), expected, "{kind:?}");
    }
}

#[test]
fn a_line_stays_in_a_cell_with_little_room_below_the_letters() {
    let low = Cell {
        baseline: 31,
        ..CELL
    };
    let areas = CellLines::of(low).areas(LineKind::Double, 1);
    let bottoms: Vec<f32> = areas.iter().map(|area| area.y + area.height).collect();
    assert_eq!(bottoms, [28.0, 32.0]);
}

#[test]
fn a_wave_goes_over_each_cell_once_and_stays_in_its_band() {
    let wave = CellLines::of(CELL).wave(2);
    assert_eq!(wave.len(), 17);
    let first = wave.first().unwrap();
    let last = wave.last().unwrap();
    assert_eq!([first.x, first.y, last.x], [0.0, 26.0, 16.0]);
    let rows = wave.iter().map(|point| point.y);
    let highest = rows.clone().fold(f32::INFINITY, f32::min);
    let lowest = rows.fold(0.0, f32::max);
    assert_eq!([highest, lowest], [24.0, 28.0]);
}
