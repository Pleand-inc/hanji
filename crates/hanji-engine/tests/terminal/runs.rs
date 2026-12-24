#![cfg(test)]

use hanji_engine::terminal::{Color, Place, Terminal};

use crate::reading::{after, cursor_of, ends_softly, look_at, rows_of, terminal_of};
use crate::settings::reading_whatever_the_calls;

const SIZE: (u16, u16) = (5, 3);

const TEXTS_AND_THEIR_ROWS: [(&str, [&str; 3]); 35] = [
    ("abc", ["abc", "", ""]),
    ("abcde", ["abcde", "", ""]),
    ("abcdefgh", ["abcde", "fgh", ""]),
    ("abcdefghijklmnopq", ["fghij", "klmno", "pq"]),
    ("abcde\r\nfg", ["abcde", "fg", ""]),
    ("\x1B[?7labcdefgh", ["abcdh", "", ""]),
    ("xyz\r\x1B[4habc", ["abcxy", "", ""]),
    ("xyz\r\x1B[4habc\x1B[4lde", ["abcde", "", ""]),
    ("\x1B(0lqkx\x1B(Bx", ["┌─┐│x", "", ""]),
    ("\x1B)0ab\x0Eqq\x0Fq", ["ab──q", "", ""]),
    ("\x1B(0한q", ["한─", "", ""]),
    ("ab한cd", ["ab한c", "d", ""]),
    ("abcd한ef", ["abcd", "한ef", ""]),
    ("한글\rabc", ["abc", "", ""]),
    ("한글\x1B[2Gab", [".ab", "", ""]),
    ("a한b\rxy", ["xy.b", "", ""]),
    ("가나다라", ["가나", "다라", ""]),
    ("가나\r다", ["다나", "", ""]),
    ("가나\x1B[2G─", [".─나", "", ""]),
    ("─────한", ["─────", "한", ""]),
    ("abcd\r─é", ["─écd", "", ""]),
    ("\x1B[?7labcd한", ["abcd", "", ""]),
    ("\x1B[4h글\r한", ["한글", "", ""]),
    ("e\u{301}f\rab", ["ab", "", ""]),
    ("e\u{301}한\r가나", ["가나", "", ""]),
    ("abc\u{301}d", ["abc\u{301}d", "", ""]),
    ("abcde\u{301}f", ["abcde\u{301}", "f", ""]),
    ("가\u{301}나", ["가\u{301}나", "", ""]),
    ("\u{600}12", ["\u{600}12", "", ""]),
    ("\u{600}한a", ["\u{600}한a", "", ""]),
    (
        "\u{1112}\u{1161}\u{11AB}a",
        ["\u{1112}\u{1161}\u{11AB}a", "", ""],
    ),
    ("🧑\u{200D}🚀a", ["🧑\u{200D}🚀a", "", ""]),
    ("abc\x1B[2b", ["abccc", "", ""]),
    ("a가\x1B[b", ["a가가", "", ""]),
    ("a\u{7F}b\x00c", ["abc", "", ""]),
];

fn after_two_calls(text: &[u8], cut: usize) -> Terminal {
    let (first, second) = text.split_at(cut);
    let mut terminal = terminal_of(SIZE.0, SIZE.1);
    terminal.take(first);
    terminal.take(second);
    terminal
}

fn links_in_the_first_row_of(terminal: &Terminal) -> Vec<bool> {
    (0..SIZE.0)
        .map(|column| terminal.link_at(Place { row: 0, column }).is_some())
        .collect()
}

#[test]
fn a_run_of_characters_stands_where_each_of_them_alone_would_stand() {
    for (text, rows) in TEXTS_AND_THEIR_ROWS {
        assert_eq!(rows_of(&after(SIZE, text)), rows, "{text:?}");
    }
}

#[test]
fn a_run_that_is_cut_at_any_byte_gives_the_same_as_in_one_call() {
    for (text, _) in TEXTS_AND_THEIR_ROWS {
        let at_once = reading_whatever_the_calls(&after(SIZE, text));
        for cut in 1..text.len() {
            let in_two_calls = after_two_calls(text.as_bytes(), cut);
            assert_eq!(
                reading_whatever_the_calls(&in_two_calls),
                at_once,
                "{text:?} {cut}"
            );
        }
    }
}

#[test]
fn a_run_up_to_the_last_column_leaves_the_wrap_pending_and_a_longer_one_makes_a_line() {
    for (text, cursor, is_pending, goes_on) in [
        ("abcd", (1, 5), false, false),
        ("abcde", (1, 5), true, false),
        ("abcdef", (2, 2), false, true),
        ("a가나", (1, 5), true, false),
        ("가나다", (2, 3), false, true),
        ("\x1B[?7labcdef", (1, 5), false, false),
    ] {
        let terminal = after(SIZE, text);
        assert_eq!(cursor_of(&terminal), cursor, "{text:?}");
        assert_eq!(terminal.is_a_wrap_pending(), is_pending, "{text:?}");
        assert_eq!(ends_softly(&terminal, 1), goes_on, "{text:?}");
    }
}

#[test]
fn a_run_ends_the_line_that_it_is_written_over_at_the_edge_that_it_covers() {
    for (over, goes_on) in [
        ("\x1B[H\x1B[2;1Hxy", false),
        ("\x1B[H\x1B[2;1H─", false),
        ("\x1B[H\x1B[2;2Hxy", true),
        ("\rxy", true),
        ("\x1B[1;4Hxy", false),
        ("\x1B[1;4H─é", false),
        ("\x1B[1;3Hxy", true),
    ] {
        let terminal = after(SIZE, &format!("abcdefgh{over}"));
        assert_eq!(ends_softly(&terminal, 1), goes_on, "{over:?}");
    }
}

#[test]
fn each_character_of_a_run_has_the_look_that_was_set_before_it() {
    let terminal = after(SIZE, "\x1B[31mab\x1B[m한\x1B[32m─\x1B[31mé");
    let colors: Vec<Color> = (1..=5)
        .map(|column| look_at(&terminal, 1, column).text)
        .collect();
    let (red, green) = (Color::OfThePalette(1), Color::OfThePalette(2));
    assert_eq!(colors, [red, red, Color::Default, Color::Default, green]);
    assert_eq!(look_at(&terminal, 2, 1).text, red);
}

#[test]
fn a_run_has_the_open_link_and_one_written_over_it_has_none() {
    let linked = "\x1B]8;;https://example.com\x1B\\ab한\x1B]8;;\x1B\\c";
    assert_eq!(
        links_in_the_first_row_of(&after(SIZE, linked)),
        [true, true, true, true, false]
    );
    assert_eq!(
        links_in_the_first_row_of(&after(SIZE, &format!("{linked}\rxy─"))),
        [false, false, false, false, false]
    );
    assert_eq!(
        links_in_the_first_row_of(&after(SIZE, &format!("{linked}\rx"))),
        [false, true, true, true, false]
    );
}

#[test]
fn a_run_with_a_byte_that_begins_no_character_has_a_mark_in_its_place() {
    let mut terminal = terminal_of(SIZE.0, SIZE.1);
    terminal.take(b"a\xED\x95b\xFF\xC3\xA9");
    assert_eq!(rows_of(&terminal), ["a\u{FFFD}b\u{FFFD}é", "", ""]);
}
