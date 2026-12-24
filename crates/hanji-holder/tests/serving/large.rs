#![cfg(test)]

use hanji_protocol::numbers::{Room, TerminalNumber};
use hanji_protocol::row::{Cell, Row};
use hanji_protocol::screen::{History, Screen};

use crate::viewer::{Viewer, room};
use crate::world::World;

const CELLS_OF_THE_ROW: usize = 1_000;
const FURTHER_POINTS_OF_A_CELL: usize = 15;
const LARGE: Room = room(1_000, 200);
const LEAST_PARTS: usize = 4;
const LINES_OF_WIDE_ROWS: &str =
    "head -c 398000 /dev/zero | tr '\\0' x; printf 'the end'; exec cat";

fn lines_with_a_row_whose_addresses_have(digits: usize) -> String {
    format!(
        "awk 'BEGIN {{
             pad = sprintf(\"%0{digits}d\", 0)
             for (n = 0; n < {FURTHER_POINTS_OF_A_CELL}; n++) marks = marks \"\\314\\201\"
             print \"short\"
             for (n = 0; n < {CELLS_OF_THE_ROW}; n++)
                 printf \"\\033]8;;http://h/%d/%s\\033\\\\a%s\", n, pad, marks
             printf \"\\033]8;;\\033\\\\\\nshort too\\nthe end\"
         }}'
         read line
         n=0; while [ $n -lt 200 ]; do echo; n=$((n+1)); done
         echo gone; exec cat"
    )
}

fn viewers_of(world: &World, lines: &str) -> (Viewer, TerminalNumber, Vec<Screen>) {
    let mut first = world.viewer();
    let agent = first.opens_lines_in(LARGE, lines).agent;
    first.shows_in(LARGE, &[agent]);
    first.until_it_shows(agent, "the end");
    let mut viewer = world.viewer();
    viewer.shows_in(LARGE, &[agent]);
    viewer.until_it_shows(agent, "the end");
    viewer.ping();
    let screens = viewer.screens_of(agent).into_iter().cloned().collect();
    (viewer, agent, screens)
}

fn is_the_large_row(row: &Row) -> bool {
    let cells = row.stretches.iter().flat_map(|stretch| &stretch.cells);
    let points = row.further_points.iter();
    cells.filter(|cell| **cell == Cell::OneCell('a')).count() == CELLS_OF_THE_ROW
        && points
            .filter(|further| further.points.len() == FURTHER_POINTS_OF_A_CELL)
            .count()
            == CELLS_OF_THE_ROW
}

fn the_large_row_alone(screens: &[Screen]) -> &Row {
    let alone = screens
        .iter()
        .filter(|screen| {
            screen
                .rows
                .iter()
                .any(|changed| is_the_large_row(&changed.row))
        })
        .collect::<Vec<_>>();
    assert_eq!(alone.len(), 1);
    assert_eq!(alone[0].rows.len(), 1);
    &alone[0].rows[0].row
}

#[test]
fn a_large_screen_comes_in_parts_with_one_sequence_number() {
    let world = World::named("parts-of-a-screen");
    let (_viewer, _, screens) = viewers_of(&world, LINES_OF_WIDE_ROWS);
    assert!(screens.len() >= LEAST_PARTS);
    let (last, before) = screens.split_last().unwrap();
    assert!(!last.more_follows);
    assert!(
        before
            .iter()
            .all(|part| part.more_follows && part.sequence == last.sequence)
    );
}

#[test]
fn a_large_history_comes_in_parts_with_the_number_of_its_request() {
    let world = World::named("parts-of-a-history");
    let (mut viewer, agent, _) = viewers_of(&world, LINES_OF_WIDE_ROWS);
    let parts = viewer.reads_history(agent, (0, 1_000)).unwrap();
    assert!(parts.len() >= LEAST_PARTS);
    let (last, before) = parts.split_last().unwrap();
    assert!(!last.more_follows);
    assert!(before.iter().all(|part| part.more_follows));
}

#[test]
fn a_row_that_is_larger_than_a_part_goes_alone_from_the_screen_and_the_history() {
    let world = World::named("larger-than-a-part");
    let lines = lines_with_a_row_whose_addresses_have(10);
    let (mut viewer, agent, screens) = viewers_of(&world, &lines);
    let shown = the_large_row_alone(&screens).clone();
    assert_eq!(shown.links.len(), CELLS_OF_THE_ROW);
    viewer.types(agent, "\n");
    viewer.until_it_shows(agent, "gone");
    let parts = viewer.reads_history(agent, (0, 3)).unwrap();
    let with_the_row = |part: &&History| part.rows.iter().any(is_the_large_row);
    let alone = parts.iter().filter(with_the_row).collect::<Vec<_>>();
    assert_eq!(alone.len(), 1);
    assert_eq!(alone[0].rows, [shown]);
}

#[test]
fn a_row_that_is_larger_than_a_message_loses_addresses_and_no_text() {
    let world = World::named("larger-than-a-message");
    let lines = lines_with_a_row_whose_addresses_have(1_026);
    let (_viewer, _, screens) = viewers_of(&world, &lines);
    let row = the_large_row_alone(&screens);
    let linked = row
        .stretches
        .iter()
        .filter(|stretch| stretch.style.link.is_some())
        .count();
    assert_eq!(linked, CELLS_OF_THE_ROW);
    assert_ne!(row.links, []);
    assert!(row.links.len() < CELLS_OF_THE_ROW);
}
