use hanji_engine::terminal::{Color, Kind, Look, Place, Terminal};

use super::{
    Rewriting, ends_written_again, gap_before, rewriting_beside_the_cursor, written_in_its_line,
};
use crate::engine_side::{cells_of, ends_softly};
use crate::failure::Failure;
use crate::moment::{Moment, Writer};
use crate::reference_side::Reference;
use crate::rewriting::{
    NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, ONE_CELL_ERASED, empty_cell_behind_a_character,
    has_only_a_background, look_as_a_sequence, to_the_place,
};
use crate::shown::ShownCell;
use crate::sizes::character_written_again;
use crate::stand_ins::Character;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RowBeforeAWideCharacter {
    row: u16,
    cells: Vec<ShownCell>,
}

pub fn gap_that_a_deletion_moved(
    engine: &mut Terminal,
    reference: &Reference,
    moment: &mut Moment,
) -> Result<Option<String>, Failure> {
    let Some(place) = place_after_a_deletion(moment) else {
        return Ok(None);
    };
    let Some(cell) = engine.cell(place) else {
        return Ok(None);
    };
    let there = reference.cell_at(place)?;
    let lost_its_look = cell.kind == Kind::Empty
        && there.kind == Kind::Empty
        && has_only_a_background(there.look)
        && there.look != cell.look;
    if !lost_its_look {
        return Ok(None);
    }
    let written = empty_cell_before_empty_cells(moment, (place, cell.look));
    Ok(Some(rewriting_beside_the_cursor(
        engine,
        moment,
        Rewriting {
            written,
            cursor: reference.cursor()?,
            wrap: String::new(),
        },
    )))
}

fn place_after_a_deletion(moment: &Moment) -> Option<Place> {
    let count = moment.number_of_the_plain_sequence(b'P')?.max(1);
    let Place { row, column } = moment.before.cursor;
    let stood_before_a_wide_character = moment
        .rows_before_a_wide_character
        .iter()
        .any(|before| before.row == row);
    (moment.before.size.columns - 1)
        .checked_sub(count)
        .filter(|gap| stood_before_a_wide_character && *gap >= column)
        .map(|column| Place { row, column })
}

fn empty_cell_before_empty_cells(moment: &mut Moment, (place, look): (Place, Look)) -> String {
    let there = to_the_place(place);
    let sequence = look_as_a_sequence(look);
    if has_only_a_background(look) {
        return [&there, &sequence, ONE_CELL_ERASED].concat();
    }
    if look.background != Color::Default {
        moment.trail.last_writer_to_the_reference = Writer::Comparison;
        let empty = moment.stand_ins.stand_in_for(&Character {
            text: String::new(),
            kind: Kind::Empty,
        });
        return [
            &there,
            &sequence,
            NEXT_CHARACTER_IN_THE_SET_OF_LETTERS,
            &empty,
        ]
        .concat();
    }
    let look_in_use = moment.look_in_use.clone();
    let empty = empty_cell_behind_a_character(moment, look);
    format!("{there}{empty}{there}\x1B[{look_in_use}m\x1B[P")
}

pub fn rows_before_a_wide_character(
    engine: &Terminal,
    reference: &Reference,
) -> Result<Vec<RowBeforeAWideCharacter>, Failure> {
    let mut rows = Vec::new();
    for row in 0..engine.size().rows {
        if ends_with_an_empty_cell(engine, row) && reference.row_goes_on(row)? {
            rows.extend(row_as_it_is(engine, row));
        }
    }
    Ok(rows)
}

fn ends_with_an_empty_cell(engine: &Terminal, row: u16) -> bool {
    engine
        .cell(end_of(engine, row))
        .is_some_and(|cell| cell.kind == Kind::Empty)
}

fn row_as_it_is(engine: &Terminal, row: u16) -> Option<RowBeforeAWideCharacter> {
    let cells = cells_of(engine.row(row)?, engine);
    Some(RowBeforeAWideCharacter { row, cells })
}

fn is_erased_before_its_gap(moment: &Moment, before: &RowBeforeAWideCharacter) -> bool {
    let Place { row, column } = moment.before.cursor;
    let reaches_the_gap =
        |count: u16| column.saturating_add(count.max(1)) >= moment.before.size.columns;
    before.row == row
        && moment
            .number_of_the_plain_sequence(b'X')
            .is_some_and(|count| !reaches_the_gap(count))
}

pub fn loses_the_look_of_a_gap_in_an_erasure(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let is_erased = moment
        .rows_before_a_wide_character
        .iter()
        .any(|before| is_erased_before_its_gap(moment, before));
    if !is_erased {
        return Ok(false);
    }
    let gap = end_of(engine, moment.after.cursor.row);
    let there = reference.cell_at(gap)?;
    Ok(engine.cell(gap).is_some_and(|cell| cell.look != there.look))
}

fn end_of(engine: &Terminal, row: u16) -> Place {
    Place {
        row,
        column: engine.size().columns.saturating_sub(1),
    }
}

pub fn gaps_whose_row_ended(
    engine: &mut Terminal,
    reference: &Reference,
    moment: &mut Moment,
) -> Result<Option<String>, Failure> {
    let mut rows = Vec::new();
    if moment.rows_before_a_wide_character.is_empty() {
        return Ok(None);
    }
    for row in 0..engine.size().rows {
        let ended_with_its_gap = !ends_softly(engine, row)
            && row_as_it_is(engine, row).is_some_and(|now| {
                moment.rows_before_a_wide_character.iter().any(|before| {
                    before.cells == now.cells
                        || before.row == row && is_erased_before_its_gap(moment, before)
                })
            });
        if !ended_with_its_gap {
            continue;
        }
        let there = reference.cell_at(end_of(engine, row))?;
        let was_emptied_anew = there.kind == Kind::Empty && has_only_a_background(there.look);
        let keeps_its_look = engine
            .cell(end_of(engine, row))
            .is_some_and(|cell| cell.look == there.look);
        if was_emptied_anew && !keeps_its_look {
            rows.push(row);
        }
    }
    if rows.is_empty() {
        return Ok(None);
    }
    let there = reference.screen()?;
    let stands_elsewhere =
        (there.cursor, there.is_a_wrap_pending) != (engine.cursor(), engine.is_a_wrap_pending());
    if stands_elsewhere {
        return Ok(None);
    }
    Ok(ends_written_again(engine, moment, rows))
}

pub fn gaps_at_a_change_of_the_size(
    engine: &mut Terminal,
    reference: &Reference,
    moment: &mut Moment,
) -> Result<Option<String>, Failure> {
    let mut written = String::new();
    for row in 1..engine.size().rows {
        let place = Place { row, column: 0 };
        let Some(cell) = engine
            .cell(place)
            .filter(|cell| cell.look != Look::default())
        else {
            continue;
        };
        let Some(gap) = gap_before(engine, place, &cell) else {
            continue;
        };
        let there = reference.cell_at(gap)?;
        let is_without_its_look = there.kind == Kind::Empty && there.look == Look::default();
        let goes_on_for_its_width =
            reference.row_goes_on(gap.row)? && reference.cell_at(place)?.kind == Kind::FirstOfTwo;
        if is_without_its_look && goes_on_for_its_width {
            written.push_str(&written_in_its_line(engine, moment, (place, cell)));
        }
    }
    if written.is_empty() {
        return Ok(None);
    }
    let there = reference.screen()?;
    let wrap = if there.is_a_wrap_pending {
        character_written_again(reference, moment, there.cursor)?
    } else {
        String::new()
    };
    Ok(Some(rewriting_beside_the_cursor(
        engine,
        moment,
        Rewriting {
            written,
            cursor: there.cursor,
            wrap,
        },
    )))
}
