use hanji_engine::terminal::{Kind, Place, ReadCell, Terminal};

use super::{Rewriting, character_at, rewriting_beside_the_cursor, written_in_its_line};
use crate::engine_side::ends_softly;
use crate::failure::Failure;
use crate::moment::{EndOfARow, Moment, Writer};
use crate::reference_side::Reference;
use crate::rewriting::{
    NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, has_only_a_background, look_as_a_sequence, to_the_place,
    write_again,
};
use crate::stand_ins::Character;

const ERASURE_UP_TO_THE_CURSOR: &str = "\x1B[1K";

pub fn row_that_goes_on_after_an_erasure(
    engine: &mut Terminal,
    reference: &Reference,
    moment: &mut Moment,
) -> Result<Option<String>, Failure> {
    let row = moment.after.cursor.row;
    let is_ended_in_the_reference_alone = moment.number_of_the_plain_sequence(b'X').is_some()
        && moment.before.end_of_its_row != EndOfARow::OfItsLine
        && ends_softly(engine, row)
        && !reference.row_goes_on(row)?;
    if !is_ended_in_the_reference_alone {
        return Ok(None);
    }
    let there = reference.screen()?;
    if there.is_a_wrap_pending {
        return Ok(None);
    }
    let Some(joined) = last_cell_joined_with_the_next(engine, moment, row) else {
        return Ok(None);
    };
    moment.trail.last_writer_to_the_reference = Writer::Comparison;
    let margins = engine.margins();
    let without_margins = [
        "\x1B[r\x1B[?7h",
        &joined,
        if moment.trail.printing.wraps {
            ""
        } else {
            "\x1B[?7l"
        },
        &format!("\x1B[{};{}r", margins.first + 1, margins.end),
    ]
    .concat();
    Ok(Some(rewriting_beside_the_cursor(
        engine,
        moment,
        Rewriting {
            written: without_margins,
            cursor: there.cursor,
            wrap: String::new(),
        },
    )))
}

fn last_cell_joined_with_the_next(
    engine: &Terminal,
    moment: &mut Moment,
    row: u16,
) -> Option<String> {
    let last = Place {
        row,
        column: engine.size().columns.saturating_sub(1),
    };
    let next = Place {
        row: row + 1,
        column: 0,
    };
    let (place, end) = character_at(engine, last)?;
    let beginning = engine.cell(next)?;
    let is_a_gap = end.kind == Kind::Empty && beginning.kind == Kind::FirstOfTwo;
    let ending = if is_a_gap {
        let left_the_gap = ReadCell {
            look: end.look,
            ..beginning
        };
        [to_the_place(last), write_again(moment, &left_the_gap)].concat()
    } else {
        let written = if end.kind == Kind::Empty {
            [to_the_place(last), empty_cell(moment, &end)].concat()
        } else {
            written_in_its_line(engine, moment, (place, end))
        };
        [&written, NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, "x"].concat()
    };
    let beginning = if beginning.kind == Kind::Empty && has_only_a_background(beginning.look) {
        [
            &look_as_a_sequence(beginning.look),
            ERASURE_UP_TO_THE_CURSOR,
        ]
        .concat()
    } else if beginning.kind == Kind::Empty {
        empty_cell(moment, &beginning)
    } else {
        write_again(moment, &beginning)
    };
    Some([ending, to_the_place(next), beginning].concat())
}

fn empty_cell(moment: &mut Moment, cell: &ReadCell) -> String {
    let empty = moment.stand_ins.stand_in_for(&Character {
        text: String::new(),
        kind: Kind::Empty,
    });
    [
        &look_as_a_sequence(cell.look),
        NEXT_CHARACTER_IN_THE_SET_OF_LETTERS,
        &empty,
    ]
    .concat()
}
