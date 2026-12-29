#![cfg(test)]

use hanji_app::drawing::composition::Composition;
use hanji_app::drawing::grid::Grid;
use hanji_app::drawing::scene::Situation;
use hanji_app::drawing::screen::{Cursor, Dimensions, Kind, Row, Screen, ScreenInUse, ScreenPart};
use hanji_app::drawing::terminal::ShownTerminal;
use hanji_app::motion::Step;
use hanji_configuration::description::CursorOptions;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::{Clusters, Item, LineKind};
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::{Appearance, Metrics, WindowState};
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_configuration::terminal::look::Look;

pub const TEXT: Rgb = Rgb::new(200, 200, 200);
pub const BACKGROUND: Rgb = Rgb::new(16, 32, 48);
pub const CURSOR: Rgb = Rgb::new(255, 180, 0);
pub const SELECTION: Rgb = Rgb::new(60, 60, 120);
pub const CELL: Size = Size {
    width: 10.0,
    height: 20.0,
};

pub fn colors() -> Colors {
    let mut level = 0;
    Colors {
        text: TEXT,
        bold: None,
        background: BACKGROUND,
        cursor: CURSOR,
        cursor_text: None,
        selection: SELECTION,
        selection_text: None,
        named: [(); 16].map(|()| {
            level += 1;
            Rgb::new(level, 2 * level, 3 * level)
        }),
    }
}

pub fn metrics(number: u32) -> Metrics {
    Metrics {
        number,
        cell: CELL,
        width_in_pixels: 20,
        height_in_pixels: 40,
        line_of_macos: 1.25,
        line_of_the_terminal: 1.25,
        families_in_use: vec!["Menlo".to_owned(), "Apple SD Gothic Neo".to_owned()],
    }
}

pub fn window() -> WindowState {
    WindowState {
        size: Size {
            width: 800.0,
            height: 600.0,
        },
        scale: 2.0,
        is_active: true,
        is_visible: true,
        is_moving: false,
        appearance: Appearance::Light,
        milliseconds_of_a_double_click: 500,
    }
}

pub fn situation() -> Situation {
    Situation {
        size: window().size,
        grid: Grid::at_the_scale(2.0, &metrics(1)).unwrap(),
        font_size: 14.0,
        colors: colors(),
        opacity: 1.0,
        bold_is_bright: false,
        cursor: CursorOptions::default(),
        is_active: true,
        a_question_or_field_takes_the_keys: false,
        step: Step {
            of_the_signs: 0,
            is_the_cursor_drawn: true,
        },
    }
}

fn is_wide(letter: char) -> bool {
    ('가'..='힣').contains(&letter)
}

pub fn add_letters(row: &mut Row, look: Look, text: &str) {
    for letter in text.chars() {
        if is_wide(letter) {
            row.push((Kind::FirstOfTwo, look), &letter.to_string());
            row.push((Kind::SecondOfTwo, look), "");
        } else {
            row.push((Kind::OneCell, look), &letter.to_string());
        }
    }
}

pub fn row_of(text: &str) -> Row {
    let mut row = Row::default();
    add_letters(&mut row, Look::default(), text);
    row
}

pub fn part_of(columns: u16, rows: Vec<Row>) -> ScreenPart {
    ScreenPart {
        dimensions: Dimensions {
            columns,
            rows: u16::try_from(rows.len()).unwrap(),
        },
        in_use: ScreenInUse::Main {
            number_of_the_first_row: 0,
        },
        numbering: 1,
        cursor: Cursor {
            is_hidden: true,
            ..Cursor::default()
        },
        changed_rows: (0..).zip(rows).collect(),
        is_followed_by_more: false,
    }
}

pub fn terminal_of(part: ScreenPart) -> ShownTerminal {
    let mut screen = Screen::default();
    screen.take(part);
    ShownTerminal {
        number: 16,
        label: "정산".to_owned(),
        area: Area::at_the_origin(window().size),
        screen,
        is_focused: true,
        ..ShownTerminal::default()
    }
}

pub fn terminal_with_a_row(row: Row) -> ShownTerminal {
    terminal_of(part_of(80, vec![row]))
}

pub fn terminal_with_the_cursor(text: &str, cursor: Cursor) -> ShownTerminal {
    let part = part_of(80, vec![row_of(text)]);
    terminal_of(ScreenPart { cursor, ..part })
}

pub fn composing(terminal: ShownTerminal, letters: &[(u8, &str)]) -> ShownTerminal {
    let mut composition = Composition::default();
    for (cells, text) in letters {
        composition.push(*cells, text);
    }
    ShownTerminal {
        composition,
        ..terminal
    }
}

pub fn cursor_at(column: u16) -> Cursor {
    Cursor {
        place: CellPlace { row: 0, column },
        ..Cursor::default()
    }
}

pub fn clusters(letters: &[(u16, u8, &str)]) -> Clusters {
    let mut clusters = Clusters::default();
    for (column, cells, text) in letters {
        clusters.push((*column, *cells), text);
    }
    clusters
}

pub fn cells(first: u16, row: u16, count: u16) -> Area {
    Area {
        x: f32::from(first) * CELL.width,
        y: f32::from(row) * CELL.height,
        width: f32::from(count) * CELL.width,
        height: CELL.height,
    }
}

pub fn point(column: u16, row: u16) -> Point {
    let Area { x, y, .. } = cells(column, row, 1);
    Point { x, y }
}

pub fn letters_in(items: &[Item]) -> Vec<(Clusters, Color)> {
    items
        .iter()
        .filter_map(|item| {
            if let Item::Cells {
                clusters, color, ..
            } = item
            {
                Some((clusters.clone(), *color))
            } else {
                None
            }
        })
        .collect()
}

pub fn fills_in(items: &[Item]) -> Vec<(Area, Color)> {
    items
        .iter()
        .filter_map(|item| {
            if let Item::Fill { area, color, .. } = item {
                Some((*area, *color))
            } else {
                None
            }
        })
        .collect()
}

pub fn lines_in(items: &[Item]) -> Vec<(LineKind, u16, Color)> {
    items
        .iter()
        .filter_map(|item| {
            if let Item::Line {
                kind, cells, color, ..
            } = item
            {
                Some((*kind, *cells, *color))
            } else {
                None
            }
        })
        .collect()
}
