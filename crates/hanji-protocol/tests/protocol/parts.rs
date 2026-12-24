#![cfg(test)]

use hanji_protocol::frame::MOST_BYTES_OF_A_MESSAGE;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{LinkNumber, Numbering};
use hanji_protocol::parts::{MOST_BYTES_OF_A_PART, in_parts, those_that_fit};
use hanji_protocol::row::{Cell, FurtherPoints, Link, Row, Style};
use hanji_protocol::screen::{
    ChangedRow, Cursor, CursorShape, History, Modes, MouseReports, Screen, ScreenInUse, SetModes,
};

use crate::samples::{REQUEST, SEQUENCE, SIZE, TERMINAL};

const BYTES_OF_THE_COUNT_OF_32_765: usize = 3;

fn row_of(character: char, columns: usize) -> Row {
    let mut row = Row::default();
    for _ in 0..columns {
        row.add(Cell::OneCell(character), Style::default());
    }
    row
}

fn row_with_links(count: u16, bytes_of_an_address: usize) -> Row {
    let mut row = Row::default();
    for column in 0..count {
        let number = LinkNumber(u64::from(column));
        let style = Style {
            link: Some(number),
            ..Style::default()
        };
        row.add(Cell::OneCell('x'), style);
        row.links.push(Link {
            number,
            address: "a".repeat(bytes_of_an_address),
        });
    }
    row
}

fn screen_of(rows: Vec<Row>) -> Screen {
    Screen {
        terminal: TERMINAL,
        sequence: SEQUENCE,
        size: SIZE,
        in_use: ScreenInUse::Alternate,
        numbering: Numbering(2),
        cursor: Cursor {
            row: 0,
            column: 0,
            is_shown: true,
            shape: CursorShape::Block,
            blinks: Some(false),
        },
        modes: Modes {
            set: SetModes::default(),
            mouse: MouseReports::None,
            level_of_modify_other_keys: 0,
            keyboard_flags: 0,
        },
        rows: (0..)
            .zip(rows)
            .map(|(place, row)| ChangedRow { place, row })
            .collect(),
        more_follows: false,
    }
}

fn history_of(rows: Vec<Row>) -> History {
    History {
        request: REQUEST,
        numbering: Numbering(2),
        number_of_the_oldest_row: 5,
        number_of_the_first_row: 10,
        rows,
        more_follows: false,
    }
}

fn only_the_last_is_false(more_follows: &[bool]) {
    let (last, before) = more_follows.split_last().unwrap();
    assert!(!last);
    assert!(before.iter().all(|more| *more));
}

#[test]
fn a_part_is_filled_up_to_its_limit() {
    let half = vec![b'x'; MOST_BYTES_OF_A_PART / 2 - BYTES_OF_THE_COUNT_OF_32_765];
    let half_and_one = [half.as_slice(), b"x"].concat();
    let counts = |things: Vec<Vec<u8>>| {
        in_parts(things)
            .unwrap()
            .iter()
            .map(Vec::len)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        counts(vec![half.clone(), half.clone(), half.clone()]),
        [2, 1]
    );
    assert_eq!(counts(vec![half, half_and_one]), [1, 1]);
}

#[test]
fn the_things_that_fit_end_before_the_first_one_that_does_not() {
    let counts = |lengths: &[usize]| {
        let things = lengths.iter().map(|length| vec![b'x'; length - 1]);
        those_that_fit(things, 100).unwrap().len()
    };
    assert_eq!(counts(&[50, 50, 1]), 2);
    assert_eq!(counts(&[50, 51, 1]), 1);
    assert_eq!(counts(&[101, 1]), 1);
}

#[test]
fn what_follows_the_parts_is_told_by_the_last_one() {
    let mut screen = screen_of(vec![row_of('x', 1_000); 70]);
    screen.more_follows = true;
    let parts = screen.in_parts().unwrap();
    assert!(parts.iter().all(|part| part.more_follows));
    let mut history = history_of(vec![row_of('x', 1_000); 70]);
    history.more_follows = true;
    let parts = history.in_parts().unwrap();
    assert!(parts.iter().all(|part| part.more_follows));
}

#[test]
fn a_screen_without_a_changed_row_is_one_part() {
    let screen = screen_of(Vec::new());
    assert_eq!(screen.clone().in_parts(), Ok(vec![screen]));
}

#[test]
fn a_screen_of_200_kib_goes_in_parts_of_one_sequence_number() {
    let screen = screen_of(vec![row_of('x', 1_000); 70]);
    let parts = screen.clone().in_parts().unwrap();
    assert!(parts.len() >= 4);
    let more_follows = parts.iter().map(|part| part.more_follows);
    only_the_last_is_false(&more_follows.collect::<Vec<_>>());
    let mut rows = Vec::new();
    for part in parts {
        rows.extend(part.rows.clone());
        let beside_the_rows = Screen {
            rows: Vec::new(),
            more_follows: false,
            ..part
        };
        assert_eq!(beside_the_rows, screen_of(Vec::new()));
    }
    assert_eq!(rows, screen.rows);
}

#[test]
fn a_history_of_200_kib_goes_in_parts_that_number_their_first_row() {
    let history = history_of(vec![row_of('x', 70); 1_000]);
    let parts = history.clone().in_parts().unwrap();
    assert!(parts.len() >= 4);
    let more_follows = parts.iter().map(|part| part.more_follows);
    only_the_last_is_false(&more_follows.collect::<Vec<_>>());
    let mut rows = Vec::new();
    for part in parts {
        assert_eq!(part.request, REQUEST);
        assert_eq!(part.numbering, Numbering(2));
        assert_eq!(part.number_of_the_oldest_row, 5);
        let rows_before = u64::try_from(rows.len()).unwrap();
        assert_eq!(part.number_of_the_first_row, 10 + rows_before);
        rows.extend(part.rows);
    }
    assert_eq!(rows, history.rows);
}

#[test]
fn a_row_larger_than_a_part_goes_alone_and_whole() {
    let rows = vec![row_of('a', 3), row_with_links(35, 2_000), row_of('b', 3)];
    let screens = screen_of(rows.clone()).in_parts().unwrap();
    let shown = screens
        .into_iter()
        .map(|part| part.rows.into_iter().map(|changed| changed.row).collect());
    assert_eq!(
        shown.collect::<Vec<Vec<Row>>>(),
        rows.iter().map(|row| vec![row.clone()]).collect::<Vec<_>>()
    );
    let histories = history_of(rows.clone()).in_parts().unwrap();
    let kept = histories.into_iter().map(|part| part.rows);
    assert_eq!(
        kept.collect::<Vec<_>>(),
        rows.into_iter().map(|row| vec![row]).collect::<Vec<_>>()
    );
}

#[test]
fn a_row_larger_than_a_message_keeps_its_text_and_the_links_that_fit() {
    let mut row = row_with_links(1_000, 1_040);
    row.further_points = (0..1_000)
        .map(|column| FurtherPoints {
            column,
            points: vec!['\u{301}'; 15],
        })
        .collect();
    let text_alone = Row {
        links: Vec::new(),
        ..row.clone()
    };
    let [part] = screen_of(vec![row.clone()])
        .in_parts()
        .unwrap()
        .try_into()
        .unwrap();
    let bytes = FromHolder::Screen(part.clone()).to_bytes().unwrap();
    assert!(bytes.len() <= 4 + MOST_BYTES_OF_A_MESSAGE);
    assert!(bytes.len() > MOST_BYTES_OF_A_MESSAGE - 4_096);
    let sent = part.rows[0].row.clone();
    let count_of_links = sent.links.len();
    assert_eq!(sent.links, row.links[..count_of_links]);
    assert_eq!(
        Row {
            links: Vec::new(),
            ..sent
        },
        text_alone
    );
    let [history] = history_of(vec![row])
        .in_parts()
        .unwrap()
        .try_into()
        .unwrap();
    assert_eq!(history.rows[0].links.len(), count_of_links);
    assert!(FromHolder::History(history).to_bytes().is_ok());
}
