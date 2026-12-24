#![cfg(test)]

use crate::state_parts::{
    Change, LETTER, NO_TITLE_AND_NO_MESSAGE, OSC, PARAMETERS, WITH_AN_APP_OF_ITS_OWN,
    WITH_THE_APP_FROM_ABOVE, as_2_bytes, as_4_bytes, as_8_bytes, blocks, cells, directory,
    history_of_one_line, idle_record, idle_with, is_refused, last_character, letters, line, lines,
    message_of_the_record, only_record, open_string, part, places_of_lines, record, record_named,
    rows, rows_of_the_history, size_of_the_state, state_with, statuses, table_of_links,
    table_of_looks, text_that_waits, title_of_the_record, with_an_app, with_its_length,
};

type Rule = (&'static str, Vec<Change>, Change);
const TEXT: u8 = 0;
const LETTER_IN_THE_FIRST_LOOK: [u8; 6] = [b'a', 0, 0, 1, 1, 0];
const FIRST_HALF: [u8; 6] = [0x5C, 0xD5, 0, 2, 0, 0];
const SECOND_HALF: [u8; 6] = [0, 0, 0, 3, 0, 0];

fn links_of_the_cells(links: &[usize]) -> Change {
    let numbers = links.iter().copied().flat_map(as_8_bytes);
    part(
        "main: links",
        &[1].into_iter().chain(numbers).collect::<Vec<_>>(),
    )
}

fn look(number: usize, attributes: u8) -> Vec<u8> {
    [&as_2_bytes(number), [attributes].as_slice(), &[0; 13]].concat()
}

fn one_link() -> Change {
    table_of_links(&[(b"", b"https://a")])
}

fn two_links() -> Change {
    table_of_links(&[(b"1", b"https://a"), (b"2", b"https://a")])
}

fn trimmed_line(cells: usize, text: &[u8]) -> Vec<u8> {
    [&as_2_bytes(cells), [1].as_slice(), &with_its_length(text)].concat()
}

fn history_that_goes_on_after(line: Vec<u8>) -> Vec<Change> {
    let mut changes = history_of_one_line(line);
    changes.push(part("history: goes on", &[1]));
    changes
}

fn main_record_and_a_child_with(what_the_child_says: &[u8]) -> Change {
    let main = record(b"", &with_an_app(b"codex", WITH_AN_APP_OF_ITS_OWN), (1, 1));
    statuses(2, &[main, record(b"a", what_the_child_says, (2, 2))])
}

fn picture(number: usize, place: [u8; 4], end_of_the_history: usize) -> Change {
    let bytes = [
        [1].as_slice(),
        &as_8_bytes(number),
        &[0],
        &place,
        &[1, 0, 0],
        &[0; 8],
        &as_8_bytes(end_of_the_history),
        &[0],
    ]
    .concat();
    part("picture", &bytes)
}

fn held_row(change: usize, row: &[u8]) -> Change {
    let bytes = [[1, 1].as_slice(), &as_8_bytes(change), &[0; 2], row].concat();
    part("main: held", &bytes)
}

fn held_picture() -> Vec<Change> {
    vec![
        picture(1, [0; 4], 0),
        part("main: held", &[1, 0]),
        table_of_looks(1, &[look(1, 1)]),
    ]
}

fn rules_of_the_cursor_and_the_screen() -> Vec<Rule> {
    let in_the_last_column = |stand: u8| part("cursor", &[0, 0, 1, 0, stand, 0]);
    let in_the_first_column = |stand: u8| part("cursor", &[0, 0, 0, 0, stand, 0]);
    let left_in = |place: [u8; 6]| part("cursor left on the main screen", &place);
    vec![
        (
            "a terminal has 2 columns or more",
            vec![in_the_first_column(0)],
            size_of_the_state(1, 1),
        ),
        (
            "the cursor is in a row of the screen",
            vec![],
            part("cursor", &[1, 0, 0, 0, 0, 0]),
        ),
        (
            "the cursor is in a column of the screen",
            vec![],
            part("cursor", &[0, 0, 2, 0, 0, 0]),
        ),
        (
            "a wrap is pending in the last column",
            vec![in_the_last_column(2)],
            in_the_first_column(2),
        ),
        (
            "the cursor stands on a character in the last column",
            vec![in_the_last_column(1)],
            in_the_first_column(1),
        ),
        (
            "no wrap is pending while the wrap is off",
            vec![part("modes", &[0, 0, 0]), in_the_last_column(1)],
            in_the_last_column(2),
        ),
        (
            "the cursor that was left is in a row of the screen",
            vec![],
            left_in([1, 0, 0, 0, 0, 0]),
        ),
        (
            "the cursor that was left has its wrap pending in the last column",
            vec![left_in([0, 0, 1, 0, 2, 0])],
            left_in([0, 0, 0, 0, 2, 0]),
        ),
        (
            "the top margin is above the bottom one",
            rows(3),
            part("margins", &[2, 0, 1, 0]),
        ),
        (
            "two rows or more are between the margins",
            rows(3),
            part("margins", &[1, 0, 2, 0]),
        ),
        ("a mode is on or off", vec![], part("modes", &[2, 0, 0])),
        (
            "one of the two screens is in use",
            vec![],
            part("in use", &[2]),
        ),
        (
            "a color is the default, of the palette or direct",
            vec![],
            part("pen", &[0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ),
        (
            "no row changed after the last change",
            vec![],
            part("main: change", &as_8_bytes(2)),
        ),
        (
            "no row of the alternate screen changed after the last change",
            vec![],
            part("alternate: change", &as_8_bytes(2)),
        ),
        (
            "the last change has a number that can rise",
            vec![],
            part("last change", &[0, 0, 0, 0, 0, 0, 0, 0x80]),
        ),
        (
            "the marked prompt begins in a row of the screen",
            vec![part("main: prompt", &[1, 0, 0, 0, 0, 0, 0])],
            part("main: prompt", &[1, 1, 0, 0, 0, 0, 0]),
        ),
        (
            "a prompt with rows in the history goes on in the first row",
            [rows(3), vec![part("main: prompt", &[1, 0, 0, 1, 0, 0, 0])]].concat(),
            part("main: prompt", &[1, 1, 0, 1, 0, 0, 0]),
        ),
    ]
}

fn rules_of_the_cells() -> Vec<Rule> {
    let wide = cells(&[FIRST_HALF, SECOND_HALF]);
    vec![
        (
            "the first half of a wide character has its second",
            vec![wide.clone()],
            cells(&[FIRST_HALF]),
        ),
        (
            "the second half of a wide character has its first",
            vec![wide.clone()],
            cells(&[SECOND_HALF]),
        ),
        (
            "both halves of a wide character have one link",
            vec![two_links(), wide, links_of_the_cells(&[1, 1])],
            links_of_the_cells(&[1, 2]),
        ),
        (
            "an empty cell has no link",
            vec![one_link(), cells(&[LETTER]), links_of_the_cells(&[1])],
            cells(&[[0; 6]]),
        ),
        (
            "an empty cell has no character",
            vec![],
            cells(&[[b'a', 0, 0, 0, 0, 0]]),
        ),
        (
            "an empty cell has no further code points",
            vec![],
            cells(&[[0, 0, 0, 0x10, 0, 0]]),
        ),
        (
            "a cell has one of the four kinds",
            vec![],
            cells(&[[b'a', 0, 0, 4, 0, 0]]),
        ),
        (
            "a cell holds a code point",
            vec![],
            cells(&[[0, 0xD8, 0, 1, 0, 0]]),
        ),
        (
            "a cell holds no control character",
            vec![],
            cells(&[[0x1B, 0, 0, 1, 0, 0]]),
        ),
        (
            "no further code point of a cell is a control character",
            vec![part(
                "main: cells",
                &[1, 0, b'a', 0, 0, 0x11, 0, 0, 1, 3, 0, 0],
            )],
            part("main: cells", &[1, 0, b'a', 0, 0, 0x11, 0, 0, 7, 0, 0, 0]),
        ),
        (
            "a row that ends hard does not go on",
            vec![part("main: end of the row", &[1, 1])],
            part("main: end of the row", &[0, 1]),
        ),
        (
            "the last character takes a cell",
            vec![],
            last_character(&['a'], 0),
        ),
        (
            "the last character takes at most two cells",
            vec![last_character(&['한'], 2)],
            last_character(&['한'], 3),
        ),
        (
            "the last character has a code point",
            vec![],
            last_character(&[], 1),
        ),
        (
            "the last character is made of code points",
            vec![],
            part("last character", &[1, 1, 0, 0, 0, 0, 0xD8, 0, 0, 1, 0]),
        ),
        (
            "the last character is no control character",
            vec![],
            last_character(&['\u{7}'], 1),
        ),
    ]
}

fn alternate_row(cells: &[u8]) -> Change {
    part("alternate: row", &[&[0; 2], cells].concat())
}

fn rules_of_the_looks() -> Vec<Rule> {
    let bold = || table_of_looks(1, &[look(1, 1)]);
    vec![
        (
            "the default look has no number of its own",
            vec![bold()],
            table_of_looks(1, &[look(1, 0)]),
        ),
        (
            "a look has one number",
            vec![table_of_looks(2, &[look(1, 1), look(2, 2)])],
            table_of_looks(2, &[look(1, 1), look(2, 1)]),
        ),
        (
            "the numbers of the looks rise",
            vec![table_of_looks(2, &[look(1, 1), look(2, 2)])],
            table_of_looks(2, &[look(2, 1), look(1, 2)]),
        ),
        (
            "the last place of the looks holds one",
            vec![bold()],
            table_of_looks(2, &[look(1, 1)]),
        ),
        (
            "a cell has a look that there is",
            vec![bold(), cells(&[LETTER_IN_THE_FIRST_LOOK])],
            table_of_looks(0, &[]),
        ),
        (
            "a cell of the alternate screen has a look that there is",
            vec![bold(), alternate_row(&[1, 0, b'a', 0, 0, 1, 1, 0, 0])],
            table_of_looks(0, &[]),
        ),
        (
            "a cell of a held picture has a look that there is",
            [
                vec![held_row(1, &[1, 0, b'a', 0, 0, 1, 1, 0, 0])],
                held_picture(),
            ]
            .concat(),
            table_of_looks(0, &[]),
        ),
        (
            "a line of the history has a look that there is",
            [
                history_of_one_line(line(1, "\u{3}\u{81}x".as_bytes())),
                vec![bold()],
            ]
            .concat(),
            table_of_looks(0, &[]),
        ),
        (
            "a gap of the history has a look that there is",
            [
                history_of_one_line(line(1, "x\u{3}\u{81}\u{2}".as_bytes())),
                vec![bold()],
            ]
            .concat(),
            table_of_looks(0, &[]),
        ),
    ]
}

fn rules_of_the_links() -> Vec<Rule> {
    let row_with_a_link =
        |link: usize| [as_2_bytes(1).as_slice(), &LETTER, &[1], &as_8_bytes(link)].concat();
    let mut rules = vec![
        (
            "a cell has a link that was begun",
            vec![one_link(), links_of_the_cells(&[1])],
            links_of_the_cells(&[2]),
        ),
        (
            "a cell of the alternate screen has a link that was begun",
            vec![one_link(), alternate_row(&row_with_a_link(1))],
            alternate_row(&row_with_a_link(2)),
        ),
        (
            "a line of the history has a link that was begun",
            [
                history_of_one_line(line(1, "\u{4}\u{81}x".as_bytes())),
                vec![one_link()],
            ]
            .concat(),
            table_of_links(&[]),
        ),
        (
            "the open link was begun",
            vec![one_link(), part("open link", &[1, 1, 0, 0, 0, 0, 0, 0, 0])],
            part("open link", &[1, 2, 0, 0, 0, 0, 0, 0, 0]),
        ),
        (
            "the open link has a number",
            vec![one_link()],
            part("open link", &[1, 0, 0, 0, 0, 0, 0, 0, 0]),
        ),
        (
            "the same address and the same id are one link",
            vec![two_links()],
            table_of_links(&[(b"1", b"https://a"), (b"1", b"https://a")]),
        ),
        (
            "a link has an address",
            vec![one_link()],
            table_of_links(&[(b"1", b"")]),
        ),
        (
            "the address of a link is UTF-8",
            vec![one_link()],
            table_of_links(&[(b"1", b"https://\xFF")]),
        ),
    ];
    for control in ["\u{1}", "\u{7F}", "\u{85}"] {
        rules.push((
            "the id of a link holds no control character",
            vec![one_link()],
            table_of_links(&[(control.as_bytes(), b"https://a")]),
        ));
        rules.push((
            "the address of a link holds no control character",
            vec![one_link()],
            table_of_links(&[(b"1", control.as_bytes())]),
        ));
    }
    rules
}

fn rules_of_the_history() -> Vec<Rule> {
    let one_letter = || history_of_one_line(line(1, b"x"));
    let one_that = |line: Vec<u8>| lines(&[line]);
    let three_columns = |line: Vec<u8>| {
        let mut changes = history_that_goes_on_after(line);
        changes.push(size_of_the_state(3, 1));
        changes
    };
    let shaped = |text: &str| line(1, text.as_bytes());
    vec![
        (
            "blocks have places",
            vec![],
            part("history: blocks", &[0, 1, 0, 0, 0]),
        ),
        (
            "bytes before the oldest line stand in a block",
            vec![blocks(1), part("history: bytes before", &as_4_bytes(1))],
            blocks(0),
        ),
        (
            "the bytes of a line stand in a block",
            one_letter(),
            blocks(0),
        ),
        ("each line has a place", one_letter(), places_of_lines(0)),
        (
            "each row of the history is numbered",
            one_letter(),
            rows_of_the_history(0),
        ),
        ("a line is UTF-8", one_letter(), one_that(line(1, b"\xFF"))),
        (
            "a line ends behind a whole cell",
            one_letter(),
            one_that(line(1, b"x\x03")),
        ),
        (
            "a line holds no control character",
            one_letter(),
            one_that(line(1, b"\x0B")),
        ),
        (
            "a character of a line has each of its code points",
            history_of_one_line(shaped("\u{6}\u{1}a\u{301}")),
            one_that(shaped("\u{6}\u{2}a\u{301}")),
        ),
        (
            "no further code point of a line is a control character",
            history_of_one_line(shaped("\u{6}\u{1}a\u{301}")),
            one_that(shaped("\u{6}\u{1}a\u{7}")),
        ),
        (
            "a line has the cells that its text takes",
            one_letter(),
            one_that(line(2, b"x")),
        ),
        (
            "a line that was not trimmed has every cell of its text",
            history_of_one_line(trimmed_line(1, b"x\x00")),
            one_that(line(1, b"x\x00")),
        ),
        (
            "a line that was trimmed keeps the cells with text",
            history_of_one_line(trimmed_line(1, b"x\x00")),
            one_that(trimmed_line(1, b"xy")),
        ),
        (
            "a line goes on where there is one",
            vec![],
            part("history: goes on", &[1]),
        ),
        (
            "a line that was trimmed does not go on",
            history_that_goes_on_after(line(2, b"xy")),
            one_that(trimmed_line(2, b"xy")),
        ),
        (
            "a line goes on behind a full row",
            three_columns(line(2, b"xy")),
            one_that(line(1, b"x")),
        ),
        (
            "a line that is full does not go on",
            history_that_goes_on_after(line(16_382, &letters(16_382))),
            one_that(line(16_384, &letters(16_384))),
        ),
    ]
}

fn rules_of_a_held_picture() -> Vec<Rule> {
    vec![
        (
            "a held picture has rows that are held",
            held_picture(),
            part("main: held", &[0]),
        ),
        (
            "rows are held for a picture",
            held_picture(),
            part("picture", &[0]),
        ),
        (
            "the rows of the screen of the picture alone are held",
            held_picture(),
            part("alternate: held", &[1, 0]),
        ),
        (
            "a held picture is no later than the last change",
            held_picture(),
            picture(2, [0; 4], 0),
        ),
        (
            "the cursor of a held picture is in a row of the screen",
            held_picture(),
            picture(1, [1, 0, 0, 0], 0),
        ),
        (
            "the cursor of a held picture is in a column of the screen",
            held_picture(),
            picture(1, [0, 0, 2, 0], 0),
        ),
        (
            "the history of a held picture ends no later than the history",
            held_picture(),
            picture(1, [0; 4], 1),
        ),
        (
            "a held row changed no later than the last change",
            [vec![held_row(1, &[0; 3])], held_picture()].concat(),
            held_row(2, &[0; 3]),
        ),
    ]
}

fn rules_of_what_arrived_in_part() -> Vec<Rule> {
    let inside_a_title = |string: Change| vec![part("reader: state", &[OSC]), string];
    let begun = |missing: u8, value: u8| part("reader: character", &[missing, value, 0, 0, 0]);
    vec![
        (
            "a character arrives outside a sequence",
            vec![begun(1, 2)],
            part("reader: state", &[PARAMETERS]),
        ),
        (
            "a character that arrived in part can become whole",
            vec![begun(1, 2)],
            begun(1, 0),
        ),
        (
            "a string is open inside an OSC or a DCS",
            inside_a_title(open_string(5, b"2;a")),
            part("reader: state", &[TEXT]),
        ),
        (
            "an open string holds no more than arrived",
            inside_a_title(open_string(5, b"2;a")),
            open_string(4, b"2;a"),
        ),
        (
            "an open string holds no control byte",
            inside_a_title(open_string(5, b"2;a")),
            open_string(5, b"2;\n"),
        ),
        (
            "an open string holds no 7F",
            inside_a_title(open_string(5, b"2;a")),
            open_string(5, b"2;\x7F"),
        ),
    ]
}

fn rules_of_what_a_program_told() -> Vec<Rule> {
    vec![
        (
            "a title holds no control character",
            vec![],
            part("title", &with_its_length(b"\n")),
        ),
        (
            "a title is UTF-8",
            vec![],
            part("title", &with_its_length(b"\xFF")),
        ),
        (
            "a reply is text",
            vec![],
            part("replies", &with_its_length(b"\xFF")),
        ),
        (
            "a host holds no control character",
            vec![directory(b"a", b"/")],
            directory(b"\n", b"/"),
        ),
        (
            "a path holds no control character",
            vec![directory(b"a", b"/")],
            directory(b"a", b"/\n"),
        ),
        (
            "a path begins with a slash",
            vec![directory(b"a", b"/b")],
            directory(b"a", b"b"),
        ),
        (
            "a copied text is UTF-8",
            vec![text_that_waits(b"a")],
            text_that_waits(b"\xFF"),
        ),
        (
            "a copied text is not empty",
            vec![text_that_waits(b"a")],
            text_that_waits(b""),
        ),
    ]
}

fn rules_of_the_statuses() -> Vec<Rule> {
    let pair = |first: Vec<u8>, second: Vec<u8>| statuses(2, &[first, second]);
    let sound_pair = || pair(idle_record(b"a", (1, 1)), idle_record(b"b", (2, 2)));
    let app_from_above = with_an_app(b"codex", WITH_THE_APP_FROM_ABOVE);
    vec![
        (
            "no part of an id is empty",
            vec![record_named(b"a/b")],
            record_named(b"a//b"),
        ),
        (
            "an id has the signs that a report may have",
            vec![record_named(b"a")],
            record_named(b"!"),
        ),
        (
            "an app has the signs that a report may have",
            vec![only_record(&with_an_app(b"a", WITH_AN_APP_OF_ITS_OWN))],
            only_record(&with_an_app(b"!", WITH_AN_APP_OF_ITS_OWN)),
        ),
        (
            "the title of a record holds no control character",
            vec![title_of_the_record(b"a")],
            title_of_the_record(b"\n"),
        ),
        (
            "the message of a record holds no control character",
            vec![message_of_the_record(b"a")],
            message_of_the_record(b"\n"),
        ),
        (
            "a record has a kind while it is blocked",
            vec![only_record(&[3, 1, 0, 0, 0, 0, 0, 1])],
            only_record(&[1, 1, 0, 0, 0, 0, 0, 1]),
        ),
        (
            "a record has a progress while it is working or blocked",
            vec![only_record(&[1, 0, 1, 40, 0, 0, 0, 1])],
            only_record(&[2, 0, 1, 40, 0, 0, 0, 1]),
        ),
        (
            "one record has an id",
            vec![sound_pair()],
            pair(idle_record(b"a", (1, 1)), idle_record(b"a", (2, 2))),
        ),
        (
            "the records stand in the order of their last report",
            vec![sound_pair()],
            pair(idle_record(b"a", (2, 2)), idle_record(b"b", (1, 1))),
        ),
        (
            "no record was reported after the last report",
            vec![sound_pair()],
            pair(idle_record(b"a", (1, 1)), idle_record(b"b", (3, 2))),
        ),
        (
            "a record got its status no later than its last report",
            vec![sound_pair()],
            pair(idle_record(b"a", (1, 2)), idle_record(b"b", (2, 2))),
        ),
        (
            "a record without an app has that of the record above it",
            vec![main_record_and_a_child_with(&app_from_above)],
            main_record_and_a_child_with(&idle_with(&NO_TITLE_AND_NO_MESSAGE)),
        ),
        (
            "an app from above is that of a record above",
            vec![main_record_and_a_child_with(&app_from_above)],
            main_record_and_a_child_with(&with_an_app(b"other", WITH_THE_APP_FROM_ABOVE)),
        ),
        (
            "an app of its own is there",
            vec![only_record(&with_an_app(b"a", WITH_AN_APP_OF_ITS_OWN))],
            only_record(&[0, 0, 0, 0, 0, 0, WITH_AN_APP_OF_ITS_OWN]),
        ),
    ]
}

#[test]
fn a_state_that_keeps_the_rules_is_read_and_one_that_breaks_one_of_them_is_refused() {
    let rules = [
        rules_of_the_cursor_and_the_screen(),
        rules_of_the_cells(),
        rules_of_the_looks(),
        rules_of_the_links(),
        rules_of_the_history(),
        rules_of_a_held_picture(),
        rules_of_what_arrived_in_part(),
        rules_of_what_a_program_told(),
        rules_of_the_statuses(),
    ]
    .concat();
    let faults: Vec<String> = rules
        .into_iter()
        .flat_map(|(name, sound, broken)| {
            let broken = [vec![broken], sound.clone()].concat();
            [
                is_refused(&state_with(&sound)).then(|| format!("{name}: kept and refused")),
                (!is_refused(&state_with(&broken))).then(|| format!("{name}: broken and read")),
            ]
        })
        .flatten()
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
}
