use hanji_engine::reader::{Event, Reader};
use hanji_engine::terminal::{Kind, Place, Row, Terminal};

use crate::failure::Failure;
use crate::shown::{ModeName, PLAIN_MODES, PRIVATE_MODES, Shown, ShownCell, ShownMode};

const STATE_OF_A_SET_MODE: u16 = 1;

pub fn screen_of(terminal: &mut Terminal) -> Shown {
    let modes = modes_asked_of(terminal);
    Shown {
        screen: terminal.screen_in_use(),
        cursor: terminal.cursor(),
        is_a_wrap_pending: terminal.is_a_wrap_pending(),
        keyboard_flags: terminal.keyboard_flags(),
        modes,
        rows: rows_of(terminal),
    }
}

#[must_use]
pub fn rows_of(terminal: &Terminal) -> Vec<Vec<ShownCell>> {
    (0..terminal.size().rows)
        .filter_map(|row| terminal.row(row))
        .map(|row| cells_of(row, terminal))
        .collect()
}

#[must_use]
pub fn cells_of(row: &Row, terminal: &Terminal) -> Vec<ShownCell> {
    (0_u16..)
        .zip(row.cells())
        .map(|(column, cell)| ShownCell {
            kind: cell.kind(),
            points: row.points_at(column).as_slice().to_vec(),
            look: terminal.look(cell.look()),
        })
        .collect()
}

#[must_use]
pub fn values_of_the_look_in_use(terminal: &mut Terminal) -> String {
    let reply = reply_to(terminal, "\x1BP$qm\x1B\\");
    String::from_utf8_lossy(&reply)
        .strip_prefix("\x1BP1$r")
        .and_then(|rest| rest.strip_suffix("m\x1B\\"))
        .unwrap_or_default()
        .to_owned()
}

pub fn letter_in_the_set_in_force(
    terminal: &Terminal,
    letter: char,
) -> Result<Option<char>, Failure> {
    let mut copy = copy_of(terminal)?;
    copy.take(format!("\r{letter}").as_bytes());
    let place = Place {
        row: copy.cursor().row,
        column: 0,
    };
    Ok(copy
        .cell(place)
        .and_then(|cell| cell.points.as_slice().first().copied()))
}

pub fn copy_with_the_cursor_restored(terminal: &Terminal) -> Result<Terminal, Failure> {
    let mut copy = copy_of(terminal)?;
    copy.take(b"\x1B8");
    Ok(copy)
}

pub fn place_of_the_saved_cursor(terminal: &mut Terminal) -> Result<Option<Place>, Failure> {
    has_a_saved_cursor(terminal)
        .then(|| copy_with_the_cursor_restored(terminal).map(|restored| restored.cursor()))
        .transpose()
}

pub fn copy_of(terminal: &Terminal) -> Result<Terminal, Failure> {
    let state = terminal.write_the_state().map_err(Failure::Engine)?;
    Terminal::read_the_state(&state).map_err(Failure::Engine)
}

#[must_use]
pub fn places_count_from_the_margins(terminal: &mut Terminal) -> bool {
    reply_to(terminal, "\x1B[?6$p").ends_with(b";1$y")
}

#[must_use]
pub fn has_a_saved_cursor(terminal: &mut Terminal) -> bool {
    reply_to(terminal, "\x1B[?1048$p").ends_with(b";1$y")
}

#[must_use]
pub fn inserts(terminal: &mut Terminal) -> bool {
    reply_to(terminal, "\x1B[4$p").ends_with(b";1$y")
}

#[must_use]
pub fn ends_softly(terminal: &Terminal, row: u16) -> bool {
    terminal.row(row).is_some_and(Row::ends_softly)
}

#[must_use]
pub fn is_empty(terminal: &Terminal, row: u16) -> bool {
    terminal
        .row(row)
        .is_some_and(|row| row.cells().iter().all(|cell| cell.kind() == Kind::Empty))
}

#[must_use]
pub fn last_row_in_use_when_cut_to(terminal: &Terminal, columns: u16) -> u16 {
    let has_text = |row: &u16| {
        (0..columns)
            .filter_map(|column| terminal.cell(Place { row: *row, column }))
            .zip((0..columns).rev())
            .any(|(cell, columns_behind_it)| match cell.kind {
                Kind::Empty | Kind::SecondOfTwo => false,
                Kind::OneCell => true,
                Kind::FirstOfTwo => columns_behind_it > 0,
            })
    };
    (0..terminal.size().rows)
        .rev()
        .find(has_text)
        .unwrap_or(0)
        .max(terminal.cursor().row)
}

#[derive(Clone, Copy, Debug)]
pub struct CursorInItsLine {
    cells_before_it: usize,
    pub is_a_wrap_pending: bool,
}

impl CursorInItsLine {
    #[must_use]
    pub fn of(terminal: &Terminal) -> Self {
        let cursor = terminal.cursor();
        let columns = usize::from(terminal.size().columns);
        let cells_when_it_goes_on = |row: &Row| {
            row.ends_softly()
                .then(|| columns - usize::from(row.leaves_a_gap()))
        };
        let on_the_screen = (0..cursor.row)
            .rev()
            .map(|row| terminal.row(row).and_then(cells_when_it_goes_on));
        let in_the_history = (0..terminal.count_of_rows_of_the_history())
            .rev()
            .map(|row| {
                let rows = terminal.rows_of_the_history(row, 1).ok()?;
                rows.first().and_then(cells_when_it_goes_on)
            });
        let cells_of_the_rows_above = on_the_screen
            .chain(in_the_history)
            .map_while(|cells| cells)
            .sum::<usize>();
        Self {
            cells_before_it: cells_of_the_rows_above + usize::from(cursor.column),
            is_a_wrap_pending: terminal.is_a_wrap_pending(),
        }
    }

    #[must_use]
    pub fn stands_at_the_cell_of(self, other: Self) -> bool {
        self.cells_up_to_the_next_character() == other.cells_up_to_the_next_character()
    }

    fn cells_up_to_the_next_character(self) -> usize {
        self.cells_before_it + usize::from(self.is_a_wrap_pending)
    }
}

pub fn rows_with_the_history_of(terminal: &Terminal) -> Result<Vec<Vec<ShownCell>>, Failure> {
    let history = terminal
        .rows_of_the_history(0, terminal.count_of_rows_of_the_history())
        .map_err(Failure::Engine)?;
    Ok(history
        .iter()
        .map(|row| cells_of(row, terminal))
        .chain(rows_of(terminal))
        .collect())
}

fn reply_to(terminal: &mut Terminal, query: &str) -> Vec<u8> {
    terminal.take_the_replies();
    terminal.take(query.as_bytes());
    terminal.take_the_replies()
}

fn modes_asked_of(terminal: &mut Terminal) -> Vec<ShownMode> {
    let plain = PLAIN_MODES.map(|mode| format!("\x1B[{mode}$p"));
    let private = PRIVATE_MODES.map(|mode| format!("\x1B[?{mode}$p"));
    let replies = reply_to(terminal, &[plain.concat(), private.concat()].concat());
    modes_in(&replies)
}

fn modes_in(replies: &[u8]) -> Vec<ShownMode> {
    let mut reader = Reader::default();
    let mut modes = Vec::new();
    for byte in replies {
        if reader.step(*byte).event != Event::ControlSequence(b'y') {
            continue;
        }
        let sequence = reader.sequence();
        if let [number, state] = sequence.parameters() {
            modes.push(ShownMode {
                name: match sequence.mark() {
                    None => ModeName::Plain(number.value),
                    Some(_) => ModeName::Private(number.value),
                },
                is_set: state.value == STATE_OF_A_SET_MODE,
            });
        }
    }
    modes
}

#[cfg(test)]
mod tests {
    use super::{
        CursorInItsLine, last_row_in_use_when_cut_to, places_count_from_the_margins, screen_of,
        values_of_the_look_in_use,
    };
    use crate::shown::{ModeName, PLAIN_MODES, PRIVATE_MODES, ShownMode};
    use hanji_engine::terminal::{Kind, Look, Size, Terminal};

    fn after(bytes: &[u8]) -> Terminal {
        let mut terminal = Terminal::new(Size {
            columns: 10,
            rows: 2,
        })
        .unwrap();
        terminal.take(bytes);
        terminal
    }

    #[test]
    fn each_mode_is_read_once_and_a_set_one_is_told() {
        let modes = screen_of(&mut after(b"\x1B[4h\x1B[?2004h\x1B[?1002h")).modes;
        assert_eq!(modes.len(), PLAIN_MODES.len() + PRIVATE_MODES.len());
        for name in [
            ModeName::Plain(4),
            ModeName::Private(2004),
            ModeName::Private(1002),
        ] {
            assert!(modes.contains(&ShownMode { name, is_set: true }));
        }
        for name in [6, 1000, 1003].map(ModeName::Private) {
            assert!(modes.contains(&ShownMode {
                name,
                is_set: false
            }));
        }
    }

    #[test]
    fn the_second_cell_of_a_wide_character_is_told_with_its_look() {
        let rows = screen_of(&mut after("\x1B[1;44m\u{D55C}".as_bytes())).rows;
        let [first, second] = &rows[0][..2] else {
            panic!("the row has two cells");
        };
        assert_eq!(second.kind, Kind::SecondOfTwo);
        assert_ne!(second.look, Look::default());
        assert_eq!(second.look, first.look);
    }

    #[test]
    fn the_look_in_use_is_told_by_its_values() {
        assert_eq!(
            values_of_the_look_in_use(&mut after(b"\x1B[1;31m")),
            "0;1;31"
        );
    }

    #[test]
    fn a_row_is_in_use_up_to_the_columns_that_stay() {
        let terminal = after("\x1B[2;4H\u{D55C}\x1B[1;1H".as_bytes());
        assert_eq!(last_row_in_use_when_cut_to(&terminal, 5), 1);
        assert_eq!(last_row_in_use_when_cut_to(&terminal, 4), 0);
        assert_eq!(last_row_in_use_when_cut_to(&after(b"\x1B[2;1H"), 4), 1);
    }

    fn stand_at_the_same_cell(output: &str, other: &str) -> bool {
        let [here, there] =
            [output, other].map(|output| CursorInItsLine::of(&after(output.as_bytes())));
        here.stands_at_the_cell_of(there)
    }

    #[test]
    fn the_cells_before_a_cursor_are_those_of_its_line() {
        let behind_eleven_cells = "12345678901";
        assert!(stand_at_the_same_cell(
            "ab\r\n12345678901",
            behind_eleven_cells
        ));
        assert!(stand_at_the_same_cell(
            "123456789012345678901",
            "123456789012345678901\r\x1B[C"
        ));
        assert!(!stand_at_the_same_cell(
            "123456789012345678901",
            behind_eleven_cells
        ));
        assert!(!stand_at_the_same_cell(
            "1234567890\r\nx",
            behind_eleven_cells
        ));
    }

    #[test]
    fn a_gap_before_a_wide_character_is_no_cell_before_the_cursor() {
        let behind_eleven_cells = "12345678901";
        let behind_twelve_cells = "123456789012";
        assert!(stand_at_the_same_cell(
            "123456789\u{D55C}",
            behind_eleven_cells
        ));
        assert!(stand_at_the_same_cell(
            "1234567890\u{D55C}",
            behind_twelve_cells
        ));
        assert!(stand_at_the_same_cell(
            "123456789\u{D55C}\rab",
            behind_twelve_cells
        ));
    }

    #[test]
    fn a_cursor_with_a_pending_wrap_stands_behind_its_character() {
        assert!(stand_at_the_same_cell("1234567890", "12345678901\x1B[2;1H"));
        assert!(!stand_at_the_same_cell("1234567890", "1234567890\x1B[10G"));
    }

    #[test]
    fn a_place_that_counts_from_the_margins_is_told() {
        assert!(places_count_from_the_margins(&mut after(b"\x1B[?6h")));
        assert!(!places_count_from_the_margins(&mut after(b"")));
    }
}
