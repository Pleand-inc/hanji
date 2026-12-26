#![cfg(test)]

use std::ops::Range;

use hanji_app::drawing::terminal::Selection;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::{Key, Modifier, Told};
use hanji_protocol::row::Row;
use hanji_protocol::screen::ChangedRow;

use crate::drawn::{labels, last_picture, opaque};
use crate::names::field;
use crate::pressed_keys::{ENTER, command, named, with};
use crate::world::{ROWS, World, row_of, tabs};

const BACKGROUND_OF_THE_BAR: Color = opaque(0xab, 0xcd, 0xef);
pub const HEIGHT_OF_THE_BAR: f32 = 40.0;
pub const ROWS_OF_THE_HISTORY: u64 = 1_000;
pub const THREE_ERRORS: [(u64, &str); 3] =
    [(10, "error 10"), (200, "error 200"), (900, "error 900")];

pub fn row_with(words: &[(u64, &str)], number: u64) -> Row {
    let mut words = words.iter();
    words
        .find(|(row, _)| *row == number)
        .map_or_else(|| row_of(&number.to_string()), |(_, text)| row_of(text))
}

pub fn write_the_output(world: &mut World, words: &[(u64, &str)], rows_of_the_history: u64) {
    world.holder.history = (0..rows_of_the_history)
        .map(|number| row_with(words, number))
        .collect();
    world.first_row = rows_of_the_history;
    let on_the_screen = (rows_of_the_history..).take(usize::from(ROWS));
    let rows = on_the_screen
        .map(|number| row_with(words, number))
        .collect();
    world.show_rows(10, rows);
}

pub fn with_the_output(words: &[(u64, &str)], rows_of_the_history: u64) -> World {
    let mut world = World::of(tabs(1));
    write_the_output(&mut world, words, rows_of_the_history);
    world.forget();
    world
}

pub fn with_the_rows(rows: Vec<Row>) -> World {
    let mut world = World::of(tabs(1));
    world.show_rows(10, rows);
    world.forget();
    world
}

pub fn write_over_the_row(world: &mut World, (place, text): (u16, &str)) {
    let mut screen = world.screen_of(10, Vec::new());
    screen.rows = vec![ChangedRow {
        place,
        row: row_of(text),
    }];
    world.show_the_screen(screen);
}

pub fn find(world: &mut World, sought: &str) {
    world.press_and_let_go(command("f"));
    world.tell(Told::Text(sought.to_owned()));
}

pub fn enter() -> Key {
    named(ENTER)
}

pub fn enter_with_shift() -> Key {
    with(named(ENTER), &[Modifier::Shift])
}

pub fn bar(world: &World) -> Option<Area> {
    last_picture(world).items.iter().find_map(|item| {
        if let Item::Fill { area, color, .. } = item {
            (*color == BACKGROUND_OF_THE_BAR).then_some(*area)
        } else {
            None
        }
    })
}

pub fn over_the_first_rows_of(terminal: Area) -> Area {
    Area {
        height: HEIGHT_OF_THE_BAR,
        ..terminal
    }
}

pub fn over_the_last_rows_of(terminal: Area) -> Area {
    Area {
        y: terminal.y + terminal.height - HEIGHT_OF_THE_BAR,
        height: HEIGHT_OF_THE_BAR,
        ..terminal
    }
}

pub fn count(world: &World) -> String {
    let bar = bar(world).unwrap();
    let mut in_the_bar = labels(last_picture(world)).into_iter().filter(|(area, _)| {
        bar.holds(Point {
            x: area.x,
            y: area.y,
        })
    });
    in_the_bar
        .next()
        .map_or_default(|(_, text)| text.to_owned())
}

pub fn word(world: &World) -> String {
    let field = field(world).unwrap();
    [
        field.before.as_str(),
        &field.selected,
        &field.composition,
        &field.after,
    ]
    .concat()
}

pub fn marks(world: &World) -> Vec<Selection> {
    let mut marks = world.session.app.scene.terminals[0].matches.clone();
    marks.sort_by_key(|mark| (mark.start.row, mark.start.column));
    marks
}

pub fn current(world: &World) -> Option<Selection> {
    world.session.app.scene.terminals[0].current_match
}

pub fn row_of_the_current_match(world: &World) -> String {
    let row = usize::from(current(world).unwrap().start.row);
    world.rows_shown(0)[row].clone()
}

pub fn letters(row: u16, columns: Range<u16>) -> Selection {
    Selection {
        start: CellPlace {
            row,
            column: columns.start,
        },
        end: CellPlace {
            row,
            column: columns.end,
        },
    }
}
