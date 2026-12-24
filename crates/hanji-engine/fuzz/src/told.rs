use hanji_engine::terminal::{Directory, Failure, Row, Terminal};
use hanji_engine_reference::engine_side::cells_of;

const ROWS_READ_AT_ONCE: usize = 100;

#[derive(PartialEq, Eq, Debug)]
struct Told {
    standing: String,
    title: String,
    directory: Option<Directory>,
    status_records: String,
    rows_of_the_history: usize,
    lines_of_the_history: usize,
}

fn told_by(terminal: &Terminal) -> Told {
    Told {
        standing: format!(
            "{:?}",
            (
                terminal.size(),
                terminal.screen_in_use(),
                terminal.cursor(),
                terminal.is_a_wrap_pending(),
                terminal.margins(),
                terminal.keyboard_flags(),
                terminal.input_modes(),
                terminal.cursor_look(),
                terminal.last_row_of_the_history_goes_on(),
            )
        ),
        title: terminal.title().to_owned(),
        directory: terminal.directory().cloned(),
        status_records: format!("{:?}", terminal.status_records()),
        rows_of_the_history: terminal.count_of_rows_of_the_history(),
        lines_of_the_history: terminal.count_of_lines_of_the_history(),
    }
}

pub fn first_part_that_differs(
    one: &Terminal,
    other: &Terminal,
) -> Result<Option<&'static str>, Failure> {
    if told_by(one) != told_by(other) {
        return Ok(Some("what is told beside the cells"));
    }
    if !have_the_same_screen(one, other) {
        return Ok(Some("the cells of the screen"));
    }
    if !have_the_same_picture(one, other)? {
        return Ok(Some("the picture that a caller reads"));
    }
    if !have_the_same_history(one, other)? {
        return Ok(Some("the rows of the history"));
    }
    Ok(None)
}

pub fn first_number_that_differs(
    one: &Terminal,
    other: &Terminal,
    since: u64,
) -> Result<Option<&'static str>, Failure> {
    let is_different = numbers_of(one, since)? != numbers_of(other, since)?;
    Ok(is_different.then_some("the numbers or the rows that changed"))
}

fn numbers_of(terminal: &Terminal, since: u64) -> Result<String, Failure> {
    let screen = terminal.read_the_screen(Some(since))?;
    let changed_rows = screen.rows.iter().map(|row| row.place).collect::<Vec<_>>();
    Ok(format!(
        "{:?}",
        (
            screen.number,
            screen.numbering,
            screen.number_of_the_first_row,
            changed_rows,
            terminal.number_of_the_held_picture(),
            terminal.bytes_of_the_history(),
            terminal.lacked_memory(),
        )
    ))
}

fn have_the_same_screen(one: &Terminal, other: &Terminal) -> bool {
    (0..one.size().rows).all(|number| match (one.row(number), other.row(number)) {
        (Some(row), Some(beside)) => are_alike((row, one), (beside, other)),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    })
}

fn have_the_same_picture(one: &Terminal, other: &Terminal) -> Result<bool, Failure> {
    let (picture, beside) = (one.read_the_screen(None)?, other.read_the_screen(None)?);
    Ok(picture.screen_in_use == beside.screen_in_use
        && picture.cursor == beside.cursor
        && picture.cursor_look == beside.cursor_look
        && picture.rows.len() == beside.rows.len()
        && picture
            .rows
            .iter()
            .zip(&beside.rows)
            .all(|(row, beside)| are_alike((&row.row, one), (&beside.row, other))))
}

fn have_the_same_history(one: &Terminal, other: &Terminal) -> Result<bool, Failure> {
    for first in (0..one.count_of_rows_of_the_history()).step_by(ROWS_READ_AT_ONCE) {
        let rows = one.rows_of_the_history(first, ROWS_READ_AT_ONCE)?;
        let others = other.rows_of_the_history(first, ROWS_READ_AT_ONCE)?;
        let are_the_same = rows
            .iter()
            .zip(&others)
            .all(|(row, beside)| are_alike((row, one), (beside, other)));
        if !are_the_same {
            return Ok(false);
        }
    }
    Ok(true)
}

fn are_alike(one: (&Row, &Terminal), other: (&Row, &Terminal)) -> bool {
    let ((row, terminal), (beside, terminal_beside)) = (one, other);
    row.ends_softly() == beside.ends_softly()
        && cells_of(row, terminal) == cells_of(beside, terminal_beside)
        && (0_u16..).zip(row.cells()).all(|(column, _)| {
            let address = row
                .link_at(column)
                .and_then(|link| terminal.address_of_the_link(link));
            let address_beside = beside
                .link_at(column)
                .and_then(|link| terminal_beside.address_of_the_link(link));
            address == address_beside
        })
}

#[cfg(test)]
mod tests {
    use super::{first_number_that_differs, first_part_that_differs};
    use hanji_engine::terminal::{Size, Terminal};

    fn after(calls: &[&[u8]]) -> Terminal {
        let mut terminal = Terminal::new(Size {
            columns: 4,
            rows: 1,
        })
        .unwrap();
        for bytes in calls {
            terminal.take(bytes);
        }
        terminal
    }

    fn difference_between(one: &[u8], other: &[u8]) -> Option<&'static str> {
        first_part_that_differs(&after(&[one]), &after(&[other])).unwrap()
    }

    #[test]
    fn each_part_that_differs_is_named() {
        assert_eq!(difference_between(b"ab", b"ab"), None);
        for other in [b"ab\x1B[?2004h".as_slice(), b"ab\x1B]2;t\x07", b"ab\r"] {
            assert_eq!(
                difference_between(b"ab", other),
                Some("what is told beside the cells")
            );
        }
        for other in [b"ac".as_slice(), b"a\x1B]8;;https://example.com\x07b"] {
            assert_eq!(
                difference_between(b"ab", other),
                Some("the cells of the screen")
            );
        }
        assert_eq!(
            difference_between(b"a\x1B[?2026h\rb", b"c\x1B[?2026h\rb"),
            Some("the picture that a caller reads")
        );
        assert_eq!(
            difference_between(b"a\r\n", b"b\r\n"),
            Some("the rows of the history")
        );
    }

    #[test]
    fn another_count_of_calls_gives_other_numbers() {
        let (one, two) = (after(&[b"ab"]), after(&[b"a", b"b"]));
        assert_eq!(first_part_that_differs(&one, &two).unwrap(), None);
        assert_eq!(first_number_that_differs(&one, &one, 0).unwrap(), None);
        assert!(first_number_that_differs(&one, &two, 0).unwrap().is_some());
    }
}
