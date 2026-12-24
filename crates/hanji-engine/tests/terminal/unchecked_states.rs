#![cfg(test)]

use hanji_engine::terminal::{Size, Terminal};

use crate::conditions::assert_that_the_conditions_hold;
use crate::state_parts::{
    Change, LETTER, PARAMETERS, as_8_bytes, cells, history_of_one_line, last_character, line,
    lines, part, rows, state_with, table_of_looks, with_its_length,
};

type Difference = (&'static str, Vec<Change>, Change);

const INTERMEDIATES: u8 = 5;
const LETTER_IN_TWO_CELLS: [[u8; 6]; 2] = [[b'a', 0, 0, 2, 0, 0], [0, 0, 0, 3, 0, 0]];
const WIDE_CHARACTER: [[u8; 6]; 2] = [[0x5C, 0xD5, 0, 2, 0, 0], [0, 0, 0, 3, 0, 0]];
const WIDE_CHARACTER_IN_ONE_CELL: [u8; 6] = [0x5C, 0xD5, 0, 1, 0, 0];
const MARK_ALONE: [u8; 6] = [0x01, 0x03, 0, 1, 0, 0];
const MOST_BYTES_OF_THE_REPLIES: usize = 65_536;

const ANSWER_THAT_THE_TERMINAL_IS_READY: &[u8] = b"\x1B[0n";
const OUTPUT: [&str; 7] = [
    "\x1B[2;2H\x1B[A\x1B[B\x1B[9C\x1B[D\x08\t\r",
    "\u{301}a한e\u{301}🧑\u{200D}🚀❤\u{FE0F}\x1B[3b한한\x1B[4h한a\x1B[4l",
    "\r\n1\n2\n3\n\x1B[S\x1B[T\x1BM\x1B[1;2r\n\n\x1B[r",
    "\x1B[6n\x1B[?7$p\x1B[5n",
    "\x1B[?1049h한alternate\n\x1B[?1049l\x1B[?47hb\x1B[?47l\x1B[?2026ha\x1B[?1049h\x1B[?2026l",
    "\x1B]133;A\x1B\\$ \x1B]133;C\x1B\\x\x1B]133;D\x1B\\\x1B[?1049l\x1B]133;A\x1B\\$ ",
    "\x1B[P\x1B[@\x1B[X\x1B[L\x1B[M\x1B[1K\x1B[J",
];

fn differences_of_the_cells() -> Vec<Difference> {
    let with_a_further_point = |further: char| {
        let mut bytes = vec![1, 0, b'a', 0, 0, 1 | 1 << 4, 0, 0];
        bytes.extend(u32::from(further).to_le_bytes());
        part("main: cells", &bytes)
    };
    let [first_half, _] = WIDE_CHARACTER;
    let look = [&[1, 0, 1], [0; 13].as_slice()].concat();
    vec![
        (
            "a letter takes two cells",
            vec![],
            cells(&LETTER_IN_TWO_CELLS),
        ),
        (
            "a wide character takes one cell",
            vec![cells(&WIDE_CHARACTER)],
            cells(&[WIDE_CHARACTER_IN_ONE_CELL]),
        ),
        (
            "a mark without a width takes a cell",
            vec![],
            cells(&[MARK_ALONE]),
        ),
        (
            "a letter that is repeated takes two cells",
            vec![],
            last_character(&['a'], 2),
        ),
        (
            "a wide character that is repeated takes one cell",
            vec![last_character(&['한'], 2)],
            last_character(&['한'], 1),
        ),
        (
            "a letter of the history takes two cells",
            history_of_one_line(line(1, b"x")),
            lines(&[line(2, b"\x06\x10x")]),
        ),
        (
            "a wide character of the history takes one cell",
            history_of_one_line(line(2, "한".as_bytes())),
            lines(&[line(1, "\u{6}\0한".as_bytes())]),
        ),
        (
            "two letters are one character",
            vec![with_a_further_point('\u{301}')],
            with_a_further_point('b'),
        ),
        (
            "the halves of a wide character have two looks",
            vec![table_of_looks(1, &[look]), cells(&WIDE_CHARACTER)],
            cells(&[first_half, [0, 0, 0, 3, 1, 0]]),
        ),
    ]
}

fn differences_of_an_open_sequence() -> Vec<Difference> {
    let inside_parameters = || part("reader: state", &[PARAMETERS]);
    let after_an_intermediate = || part("reader: state", &[INTERMEDIATES]);
    vec![
        (
            "a letter is the mark of a sequence",
            vec![
                inside_parameters(),
                part("reader: parameters", &[1, b'?', 0, 0, 0, 0]),
            ],
            part("reader: parameters", &[1, b'm', 0, 0, 0, 0]),
        ),
        (
            "a parameter that was not given has a value",
            vec![
                inside_parameters(),
                part("reader: parameters", &[0, 1, 0, 0, 0, 5, 0, 1, 0]),
            ],
            part("reader: parameters", &[0, 1, 0, 0, 0, 5, 0, 0, 0]),
        ),
        (
            "a letter is an intermediate byte",
            vec![
                after_an_intermediate(),
                part("reader: intermediates", &[1, 0, 0, 0, b'$', 0]),
            ],
            part("reader: intermediates", &[1, 0, 0, 0, b'm', 0]),
        ),
        (
            "FF is an intermediate byte",
            vec![
                after_an_intermediate(),
                part("reader: intermediates", &[1, 0, 0, 0, b'$', 0]),
            ],
            part("reader: intermediates", &[1, 0, 0, 0, 0xFF, 0]),
        ),
    ]
}

fn differences_of_the_screens() -> Vec<Difference> {
    let cursor_in_row = |row: u8| part("cursor", &[row, 0, 0, 0, 0, 0]);
    let between_the_margins = || {
        let mut changes = vec![
            part("margins", &[1, 0, 3, 0]),
            part("modes", &[1, 0, 1]),
            cursor_in_row(1),
        ];
        changes.extend(rows(4));
        changes
    };
    let picture = |numbering: usize, goes_on: u8| {
        let bytes = [
            [1].as_slice(),
            &as_8_bytes(1),
            &[0; 5],
            &[1, 0, 0],
            &as_8_bytes(numbering),
            &as_8_bytes(0),
            &[goes_on],
        ]
        .concat();
        part("picture", &bytes)
    };
    let held = || vec![part("main: held", &[1, 0]), picture(0, 0)];
    let mut saved = [0; 25];
    saved[0] = 1;
    vec![
        (
            "the cursor is above the margins in origin mode",
            between_the_margins(),
            cursor_in_row(0),
        ),
        (
            "the cursor is below the margins in origin mode",
            between_the_margins(),
            cursor_in_row(3),
        ),
        (
            "a prompt is on the alternate screen",
            vec![],
            part("alternate: prompt", &[1, 0, 0, 0, 0, 0, 0]),
        ),
        (
            "a prompt has rows in a history without rows",
            vec![part("main: prompt", &[1, 0, 0, 0, 0, 0, 0])],
            part("main: prompt", &[1, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF]),
        ),
        (
            "the alternate screen holds a letter while the main one is in use",
            vec![],
            part("alternate: row", &[0, 0, 1, 0, b'a', 0, 0, 1, 0, 0, 0]),
        ),
        (
            "the last row of the screen goes on",
            vec![cells(&[LETTER, LETTER])],
            part("main: end of the row", &[1, 1]),
        ),
        (
            "the alternate screen was entered with a cursor that is not saved",
            vec![
                part("in use", &[1]),
                part("entry of the alternate screen", &[1, 1]),
                part("main: saved", &saved),
            ],
            part("main: saved", &[0]),
        ),
        (
            "a held picture has a later numbering than the history",
            held(),
            picture(1, 0),
        ),
        (
            "a history without rows goes on in a held picture",
            held(),
            picture(0, 1),
        ),
    ]
}

fn differences_of_the_replies() -> Vec<Difference> {
    let replies = |bytes: &[u8]| part("replies", &with_its_length(bytes));
    vec![
        (
            "text waits as a reply",
            vec![replies(ANSWER_THAT_THE_TERMINAL_IS_READY)],
            replies("한 \x1B[1m\r".as_bytes()),
        ),
        (
            "a sequence without an end waits as a reply",
            vec![replies(ANSWER_THAT_THE_TERMINAL_IS_READY)],
            replies(b"\x1B]2;"),
        ),
    ]
}

fn assert_that_the_conditions_hold_after_each_part(terminal: &mut Terminal, case: &str) {
    for part in OUTPUT {
        terminal.take(part.as_bytes());
        assert_that_the_conditions_hold(terminal, case);
        let replies = terminal.take_the_replies();
        assert!(replies.len() <= MOST_BYTES_OF_THE_REPLIES, "{case}");
        let is_answered = replies.ends_with(ANSWER_THAT_THE_TERMINAL_IS_READY);
        assert_eq!(is_answered, part.ends_with("\x1B[5n"), "{case}: {part:?}");
        let state = terminal.write_the_state().unwrap();
        assert!(Terminal::read_the_state(&state).is_ok(), "{case}: {part:?}");
    }
}

#[test]
fn a_state_that_differs_in_what_is_not_checked_is_read_and_its_engine_keeps_the_conditions() {
    let differences = [
        differences_of_the_replies(),
        differences_of_the_cells(),
        differences_of_an_open_sequence(),
        differences_of_the_screens(),
    ]
    .concat();
    for (case, sound, difference) in differences {
        assert!(
            Terminal::read_the_state(&state_with(&sound)).is_ok(),
            "{case}"
        );
        let state = state_with(&[vec![difference], sound].concat());
        let mut terminal = Terminal::read_the_state(&state).expect(case);
        assert_that_the_conditions_hold(&terminal, case);
        assert_that_the_conditions_hold_after_each_part(&mut terminal, case);
        for (columns, rows) in [(7, 5), (2, 1)] {
            terminal.change_the_size(Size { columns, rows }).unwrap();
            assert_that_the_conditions_hold(&terminal, case);
            assert_that_the_conditions_hold_after_each_part(&mut terminal, case);
        }
    }
}

#[test]
fn an_engine_from_a_state_that_differs_changes_its_size_before_it_gets_output() {
    for (case, sound, difference) in
        [differences_of_the_cells(), differences_of_the_screens()].concat()
    {
        let state = state_with(&[vec![difference], sound].concat());
        for (columns, rows) in [(7, 5), (3, 1), (2, 3)] {
            let mut terminal = Terminal::read_the_state(&state).expect(case);
            terminal.change_the_size(Size { columns, rows }).unwrap();
            assert_that_the_conditions_hold(&terminal, case);
            assert_that_the_conditions_hold_after_each_part(&mut terminal, case);
        }
    }
}
