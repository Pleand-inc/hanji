use hanji_engine::terminal::{Color, Kind, Look, Place, ScreenInUse, Terminal};

use super::{Rewriting, rewriting_beside_the_cursor};
use crate::engine_side::{ends_softly, rows_of};
use crate::failure::Failure;
use crate::moment::Moment;
use crate::reference_side::Reference;
use crate::rewriting::{ONE_CELL_ERASED, to_the_place};
use crate::shown::{Shown, ShownCell};
use crate::sizes::character_written_again;

pub fn drop_the_looks_of_empty_cells_of_no_line(
    engine: &mut Terminal,
    reference: &mut Reference,
    moment: &mut Moment,
) -> Result<bool, Failure> {
    let written = reference.screen()?;
    let mut shown = written.clone();
    moment.stand_ins.show_what_they_stand_for(&mut shown);
    if !were_wrapped_or_came_back(engine, moment) || !has_its_rows_in_place(engine, &shown) {
        return Ok(false);
    }
    let comes_from_the_alternate_screen =
        moment.leaves_the_alternate_screen() && !moment.restores_the_cursor();
    let cursor_of_a_line = (!comes_from_the_alternate_screen).then(|| engine.cursor());
    let places = places_behind_the_lines(engine, cursor_of_a_line)
        .into_iter()
        .filter(|place| cell_of(&shown, *place).is_some_and(is_empty_with_a_look_alone))
        .collect::<Vec<_>>();
    if places.is_empty() {
        return Ok(false);
    }
    let is_a_look_of_the_reference = places
        .iter()
        .any(|place| cell_of(&written, *place).is_some_and(|cell| cell.kind == Kind::Empty));
    let erasures = places
        .into_iter()
        .map(|place| [&to_the_place(place), ONE_CELL_ERASED].concat())
        .collect::<String>();
    let wrap = if written.is_a_wrap_pending {
        character_written_again(reference, moment, written.cursor)?
    } else {
        String::new()
    };
    let erased = rewriting_beside_the_cursor(
        engine,
        moment,
        Rewriting {
            written: format!("\x1B[m{erasures}"),
            cursor: written.cursor,
            wrap,
        },
    );
    reference.take(erased.as_bytes());
    Ok(is_a_look_of_the_reference)
}

fn were_wrapped_or_came_back(engine: &Terminal, moment: &Moment) -> bool {
    let were_wrapped = moment.changes_the_columns()
        || moment
            .cursors_behind_the_text
            .are_kept_at_the_switch_back(moment);
    let came_back =
        engine.count_of_rows_of_the_history() < moment.rows_of_the_history_before_the_size;
    moment.after.screen == ScreenInUse::Main && (were_wrapped || came_back)
}

fn has_its_rows_in_place(engine: &Terminal, shown: &Shown) -> bool {
    let text_of = |rows: &[Vec<ShownCell>]| {
        rows.iter()
            .flatten()
            .map(|cell| (cell.kind, cell.points.clone()))
            .collect::<Vec<_>>()
    };
    engine.cursor().row == shown.cursor.row && text_of(&rows_of(engine)) == text_of(&shown.rows)
}

fn places_behind_the_lines(engine: &Terminal, cursor_of_a_line: Option<Place>) -> Vec<Place> {
    let is_behind_the_cursor = |place: &Place| {
        cursor_of_a_line
            .is_none_or(|cursor| cursor.row != place.row || place.column > cursor.column)
    };
    let is_plain_and_empty = |place: &Place| {
        engine
            .cell(*place)
            .is_some_and(|cell| cell.kind == Kind::Empty && cell.look == Look::default())
    };
    (0..engine.size().rows)
        .filter(|row| !ends_softly(engine, *row))
        .flat_map(|row| {
            (0..engine.size().columns)
                .rev()
                .map(move |column| Place { row, column })
                .take_while(|place| is_behind_the_cursor(place) && is_plain_and_empty(place))
        })
        .collect()
}

fn cell_of(shown: &Shown, place: Place) -> Option<&ShownCell> {
    shown
        .rows
        .get(usize::from(place.row))?
        .get(usize::from(place.column))
}

fn is_empty_with_a_look_alone(cell: &ShownCell) -> bool {
    cell.kind == Kind::Empty
        && cell.look != Look::default()
        && cell.look.background == Color::Default
}

#[cfg(test)]
mod tests {
    use super::drop_the_looks_of_empty_cells_of_no_line;
    use crate::moment::Moment;
    use crate::reference_side::Reference;
    use hanji_engine::terminal::{Size, Terminal};

    const SIZE: Size = Size {
        columns: 4,
        rows: 3,
    };
    const PLAIN: &str = "\x1B[1;3H\u{231A}\u{FE0E}\x1B[3;1H";
    const WITH_A_LOOK: &str = "\x1B[1;3H\x1B[1m\u{231A}\u{FE0E}\x1B[3;1H";
    const WITH_A_BACKGROUND: &str = "\x1B[1;3H\x1B[1;44m\u{231A}\u{FE0E}\x1B[3;1H";
    const PLAIN_AT_THE_CURSOR: &str = "\x1B[1;3H\u{231A}\u{FE0E}";
    const WITH_A_LOOK_AT_THE_CURSOR: &str = "\x1B[1;3H\x1B[1m\u{231A}\u{FE0E}";
    const PLAIN_IN_A_ROW_THAT_GOES_ON: &str = "\x1B[1;4H\u{D55C}\x1B[3;1H";
    const WITH_A_LOOK_IN_A_ROW_THAT_GOES_ON: &str = "\x1B[1;4H\x1B[1m\u{D55C}\x1B[3;1H";
    const SWITCH_TO_THE_ALTERNATE_SCREEN: &str = "\x1B[?47h";

    fn is_dropped(outputs: [&str; 2], start: &str, columns_before: u16) -> bool {
        let [of_the_engine, of_the_reference] = outputs;
        let mut engine = Terminal::new(SIZE).unwrap();
        engine.take([start, of_the_engine].concat().as_bytes());
        let mut reference = Reference::new(SIZE).unwrap();
        reference.take([start, of_the_reference].concat().as_bytes());
        let mut moment = Moment::at_the_start_of(&engine).unwrap();
        moment.before.size.columns = columns_before;
        drop_the_looks_of_empty_cells_of_no_line(&mut engine, &mut reference, &mut moment).unwrap()
    }

    #[test]
    fn a_look_that_the_reference_alone_has_is_dropped_behind_a_line_that_was_wrapped() {
        let looked = [PLAIN, WITH_A_LOOK];
        assert!(is_dropped(looked, "", 5));
        assert!(!is_dropped(looked, "", 4));
        assert!(!is_dropped(looked, SWITCH_TO_THE_ALTERNATE_SCREEN, 5));
        for others in [
            [PLAIN, WITH_A_BACKGROUND],
            [PLAIN_AT_THE_CURSOR, WITH_A_LOOK_AT_THE_CURSOR],
            [
                PLAIN_IN_A_ROW_THAT_GOES_ON,
                WITH_A_LOOK_IN_A_ROW_THAT_GOES_ON,
            ],
        ] {
            assert!(!is_dropped(others, "", 5), "{others:?}");
        }
    }
}
