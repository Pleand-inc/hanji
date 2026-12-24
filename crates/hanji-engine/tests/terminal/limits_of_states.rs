#![cfg(test)]

use crate::state_parts::{
    Change, DCS, LETTER, OSC, PARAMETERS, WITH_AN_APP_OF_ITS_OWN, as_2_bytes, as_4_bytes, blocks,
    cells, directory, history_of_one_line, idle_record, is_refused, last_character, letters, line,
    lines, message_of_the_record, only_record, open_string, part, places_of_lines, record_named,
    rows, rows_of_the_history, size_of_the_state, state_with, statuses, table_of_links,
    table_of_looks, text_that_waits, title_of_the_record, with_an_app, with_its_length,
};

type Limit = (&'static str, usize, fn(usize) -> Vec<u8>);
const INTERMEDIATES: u8 = 5;
const LONGEST_ADDRESS: usize = 2_083;
const BLOCKS_THAT_LEAVE_ROOM_FOR_LINES: usize = 63;
const GAP: u8 = 2;

fn look_in_a_color_of_its_own(number: usize) -> Vec<u8> {
    let [low, high] = as_2_bytes(number);
    let color_of_the_text = [2, low, high, 0];
    [
        &as_2_bytes(number),
        [0; 2].as_slice(),
        &color_of_the_text,
        &[0; 8],
    ]
    .concat()
}

fn state_inside_a_string(state: u8, opening: &[u8], count: usize) -> Vec<u8> {
    let mut string = opening.to_vec();
    string.resize(count, b'a');
    state_with(&[
        part("reader: state", &[state]),
        open_string(count + 2, &string),
    ])
}

fn keyboard_stack(entries: usize) -> Vec<u8> {
    with_its_length(&vec![1; entries])
}

const LIMITS: [Limit; 40] = [
    ("the columns", 1_000, |count| {
        state_with(&[size_of_the_state(count, 1)])
    }),
    ("the rows", 500, |count| state_with(&rows(count))),
    ("the looks beside the default one", 65_534, |count| {
        let looks: Vec<_> = (1..=count).map(look_in_a_color_of_its_own).collect();
        state_with(&[table_of_looks(count, &looks)])
    }),
    ("the links", 4_096, |count| {
        state_with(&[table_of_links(&vec![
            (b"".as_slice(), b"a".as_slice());
            count
        ])])
    }),
    ("the bytes of the links", 1_048_576, |count| {
        let addresses = letters(count);
        let links: Vec<(&[u8], _)> = addresses
            .chunks(LONGEST_ADDRESS)
            .map(|address| (b"".as_slice(), address))
            .collect();
        state_with(&[table_of_links(&links)])
    }),
    ("the address of a link", LONGEST_ADDRESS, |count| {
        state_with(&[table_of_links(&[(b"", &letters(count))])])
    }),
    ("the id of a link", 250, |count| {
        state_with(&[table_of_links(&[(&letters(count), b"https://a")])])
    }),
    ("the lines of the history", 10_000, |count| {
        state_with(&[
            places_of_lines(count),
            lines(&vec![line(0, b""); count]),
            rows_of_the_history(count),
        ])
    }),
    ("the places of the lines", 10_512, |count| {
        state_with(&[places_of_lines(count)])
    }),
    ("the bytes of the history", 5_333, |count| {
        state_with(&[
            blocks(BLOCKS_THAT_LEAVE_ROOM_FOR_LINES),
            places_of_lines(count),
        ])
    }),
    ("the bytes before the oldest line", 65_535, |count| {
        state_with(&[blocks(2), part("history: bytes before", &as_4_bytes(count))])
    }),
    ("the bytes of a line of 2 cells", 211, |count| {
        let mut text = vec![GAP; count - 2];
        text.extend(b"xy");
        state_with(&history_of_one_line(line(2, &text)))
    }),
    ("the cells of a line", 17_384, |count| {
        state_with(&history_of_one_line(line(count, &letters(count))))
    }),
    ("the code points of a character", 16, |count| {
        let mut points = vec!['\u{301}'; count];
        points[0] = 'a';
        state_with(&[last_character(&points, 1)])
    }),
    ("the waiting replies", 65_536, |count| {
        state_with(&[part("replies", &with_its_length(&letters(count)))])
    }),
    ("the bytes of an open OSC", 4_094, |count| {
        state_inside_a_string(OSC, b"2;", count)
    }),
    ("the bytes of an open clipboard", 1_399_998, |count| {
        state_inside_a_string(OSC, b"52;", count)
    }),
    ("the bytes of an open DCS", 4_094, |count| {
        state_inside_a_string(DCS, b"$q", count)
    }),
    ("the parameters and the one that is too many", 25, |count| {
        let parameters = [0, 0, 1, 0].repeat(count.min(24));
        let bytes = [[0].as_slice(), &as_4_bytes(count), &parameters].concat();
        state_with(&[
            part("reader: state", &[PARAMETERS]),
            part("reader: parameters", &bytes),
        ])
    }),
    (
        "the intermediate bytes and the one that is too many",
        3,
        |count| {
            let bytes = [as_4_bytes(count).as_slice(), b"  "].concat();
            state_with(&[
                part("reader: state", &[INTERMEDIATES]),
                part("reader: intermediates", &bytes),
            ])
        },
    ),
    ("the title", 1_024, |count| {
        state_with(&[part("title", &with_its_length(&letters(count)))])
    }),
    ("the path of the directory", 1_024, |count| {
        let mut path = letters(count);
        path[0] = b'/';
        state_with(&[directory(b"", &path)])
    }),
    ("the host and the path of the directory", 4_084, |count| {
        state_with(&[directory(&letters(count - 1), b"/")])
    }),
    ("the status records", 64, |count| {
        let records: Vec<_> = (1..=count)
            .map(|number| idle_record(number.to_string().as_bytes(), (number, number)))
            .collect();
        state_with(&[statuses(count, &records)])
    }),
    ("the id of a record", 128, |count| {
        let id: Vec<u8> = (1..=count)
            .map(|place| if place % 33 == 0 { b'/' } else { b'a' })
            .collect();
        state_with(&[record_named(&id)])
    }),
    ("the parts of the id of a record", 8, |count| {
        state_with(&[record_named(vec!["a"; count].join("/").as_bytes())])
    }),
    ("the signs of a part of the id of a record", 32, |count| {
        state_with(&[record_named(&letters(count))])
    }),
    ("the app of a record", 32, |count| {
        state_with(&[only_record(&with_an_app(
            &letters(count),
            WITH_AN_APP_OF_ITS_OWN,
        ))])
    }),
    ("the progress of a record", 100, |count| {
        let progress = u8::try_from(count).unwrap();
        state_with(&[only_record(&[1, 0, 1, progress, 0, 0, 0, 1])])
    }),
    ("the title of a record", 192, |count| {
        state_with(&[title_of_the_record(&letters(count))])
    }),
    ("the message of a record", 2_049, |count| {
        state_with(&[message_of_the_record(&letters(count))])
    }),
    ("the keyboard stack of the main screen", 8, |count| {
        state_with(&[part("main: keyboard", &keyboard_stack(count))])
    }),
    ("the keyboard stack of the alternate screen", 8, |count| {
        state_with(&[part("alternate: keyboard", &keyboard_stack(count))])
    }),
    ("the keyboard stack before the command", 8, |count| {
        let stack = keyboard_stack(count);
        let bytes = [[1].as_slice(), &[0; 8], &stack, &[1]].concat();
        state_with(&[part("command", &bytes)])
    }),
    ("the keyboard flags", 31, |flags| {
        let flags = u8::try_from(flags).unwrap();
        state_with(&[part("main: keyboard", &with_its_length(&[flags]))])
    }),
    ("the copied text", 1_000_000, |count| {
        state_with(&[text_that_waits(&letters(count))])
    }),
    ("the cells of a row", 2, |count| {
        state_with(&[cells(&vec![LETTER; count])])
    }),
    ("the row of the cursor that is saved", 499, |row| {
        let place = [as_2_bytes(row), as_2_bytes(0)].concat();
        state_with(&[saved_cursor(&place)])
    }),
    ("the column of the cursor that is saved", 999, |column| {
        let place = [as_2_bytes(0), as_2_bytes(column)].concat();
        state_with(&[saved_cursor(&place)])
    }),
    ("the end of the margins", 3, |end| {
        let mut changes = vec![part("margins", &[[0; 2], as_2_bytes(end)].concat())];
        changes.extend(rows(3));
        state_with(&changes)
    }),
];

fn saved_cursor(place: &[u8]) -> Change {
    part("main: saved", &[[1].as_slice(), place, &[0; 20]].concat())
}

#[test]
fn a_state_at_a_limit_is_read_and_one_past_it_is_refused() {
    let faults: Vec<String> = LIMITS
        .iter()
        .flat_map(|(name, most, state_of)| {
            [
                is_refused(&state_of(*most)).then(|| format!("{name}: {most} is refused")),
                (!is_refused(&state_of(most + 1))).then(|| format!("{name}: {} is read", most + 1)),
            ]
        })
        .flatten()
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
}
