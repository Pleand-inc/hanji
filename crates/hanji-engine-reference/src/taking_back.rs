use hanji_engine::terminal::{Color, Kind, Look, Place, ScreenInUse};

use crate::failure::Failure;
use crate::moment::Moment;
use crate::reference_side::Reference;
use crate::rewriting::{ONE_CELL_ERASED, to_the_place};
use crate::sizes::character_written_again;

pub fn take_back_the_empty_cells_that_belong_to_no_line(
    reference: &mut Reference,
    moment: &mut Moment,
    a_look_was_given: bool,
) -> Result<(), Failure> {
    let erasures = erasures_of_such_cells(reference, moment, a_look_was_given)?;
    if erasures.is_empty() {
        return Ok(());
    }
    let cursor = moment.before.cursor;
    let back = if moment.before.is_a_wrap_pending {
        character_written_again(reference, moment, cursor)?
    } else {
        format!("{}\x1B[{}m", to_the_place(cursor), moment.look_in_use)
    };
    reference.take(["\x1B[r\x1B[m", &erasures, &back].concat().as_bytes());
    Ok(())
}

fn erasures_of_such_cells(
    reference: &Reference,
    moment: &Moment,
    a_look_was_given: bool,
) -> Result<String, Failure> {
    let drops_a_look = moment.changes_the_columns() && moment.before.screen == ScreenInUse::Main;
    let written = reference.screen()?;
    let mut shown = written.clone();
    moment.stand_ins.show_what_they_stand_for(&mut shown);
    let mut erasures = String::new();
    for (row, (written, shown)) in (0..).zip(written.rows.iter().zip(&shown.rows)) {
        if reference.row_goes_on(row)? {
            continue;
        }
        let behind_the_line = (0..moment.before.size.columns)
            .zip(written.iter().zip(shown))
            .rev()
            .take_while(|(column, (_, shown))| {
                shown.kind == Kind::Empty
                    && shown.look.background == Color::Default
                    && !is_up_to_a_cursor(
                        moment,
                        Place {
                            row,
                            column: *column,
                        },
                    )
            });
        for (column, (written, shown)) in behind_the_line {
            let holds_a_stand_in = written.kind != Kind::Empty;
            let is_taken_back = if shown.look == Look::default() {
                holds_a_stand_in
            } else {
                drops_a_look && (holds_a_stand_in || a_look_was_given)
            };
            if is_taken_back {
                erasures.push_str(&to_the_place(Place { row, column }));
                erasures.push_str(ONE_CELL_ERASED);
            }
        }
    }
    Ok(erasures)
}

fn is_up_to_a_cursor(moment: &Moment, place: Place) -> bool {
    [
        Some(moment.before.cursor),
        moment.saved_cursor_before_the_size,
    ]
    .into_iter()
    .flatten()
    .any(|cursor| cursor.row == place.row && place.column <= cursor.column)
}
