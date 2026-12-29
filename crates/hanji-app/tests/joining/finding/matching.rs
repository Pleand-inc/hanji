#![cfg(test)]

use hanji_app::drawing::terminal::Selection;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::told::Clipboard;
use hanji_protocol::row::{Cell, FurtherPoints, Row, Style};

use super::searched::{
    THREE_ERRORS, count, current, find, letters, marks, row_of_the_current_match, with_the_output,
    with_the_rows, word,
};
use crate::pressed_keys::{BACKSPACE, command, named};
use crate::world::{COLUMNS, row_of, wrapped};

const LETTERS_OF_GYEOL: [char; 3] = ['\u{1100}', '\u{1167}', '\u{11AF}'];
const LETTERS_OF_JE: [char; 2] = ['\u{110C}', '\u{1166}'];
const LETTERS_OF_GAK: [char; 3] = ['\u{1100}', '\u{1161}', '\u{11A8}'];

fn decomposed(syllables: &[&[char]], after: &str) -> Row {
    let mut row = Row::default();
    for (column, syllable) in (0..).step_by(2).zip(syllables) {
        let (first, further) = syllable.split_first().unwrap();
        row.add(Cell::FirstOfTwo(*first), Style::default());
        row.add(Cell::SecondOfTwo, Style::default());
        row.further_points.push(FurtherPoints {
            column,
            points: further.to_vec(),
        });
    }
    for letter in after.chars() {
        row.add(Cell::OneCell(letter), Style::default());
    }
    row
}

fn count_in(rows: Vec<Row>, sought: &str) -> String {
    let mut world = with_the_rows(rows);
    find(&mut world, sought);
    count(&world)
}

fn rows_of(texts: &[&str]) -> Vec<Row> {
    texts.iter().map(|text| row_of(text)).collect()
}

#[test]
fn the_newest_match_is_the_current_one_and_is_brought_into_view() {
    let mut world = with_the_output(&THREE_ERRORS, 1_000);

    find(&mut world, "error");

    assert_eq!(row_of_the_current_match(&world), "error 900");
    assert_eq!(count(&world), "1/3");
}

#[test]
fn each_letter_looks_for_the_newest_match_anew() {
    let mut world = with_the_output(&[(10, "error"), (900, "era")], 1_000);
    find(&mut world, "er");
    assert_eq!(row_of_the_current_match(&world), "era");

    world.type_text("r");

    assert_eq!(row_of_the_current_match(&world), "error");
    assert_eq!(count(&world), "1/1");
}

#[test]
fn a_syllable_in_composition_counts_as_typed() {
    let mut world = with_the_rows(rows_of(&["결정", "결제"]));
    find(&mut world, "결");
    assert_eq!(count(&world), "1/2");

    world.compose("제");

    assert_eq!(word(&world), "결제");
    assert_eq!(count(&world), "1/1");
}

#[test]
fn a_word_that_stands_nowhere_leaves_the_view() {
    let mut world = with_the_output(&THREE_ERRORS, 1_000);
    let before = world.rows_shown(0);

    find(&mut world, "zzz");

    assert_eq!(count(&world), "없음");
    assert_eq!(world.rows_shown(0), before);
}

#[test]
fn an_emptied_field_shows_no_count_and_marks_nothing() {
    let mut world = with_the_output(&THREE_ERRORS, 1_000);
    find(&mut world, "error");
    assert_eq!(count(&world), "1/3");

    for _ in 0..5 {
        world.press_and_let_go(named(BACKSPACE));
    }

    assert_eq!(count(&world), "");
    assert_eq!(marks(&world), []);
    assert_eq!(current(&world), None);
}

#[test]
fn a_match_is_the_text_itself_whatever_its_case() {
    let cases = [
        (rows_of(&["Error", "ERROR", "error"]), "eRRor", "1/3"),
        (rows_of(&["a.c", "abc"]), "a.c", "1/1"),
        (rows_of(&["err", "or"]), "error", "없음"),
    ];
    for (rows, word, wanted) in cases {
        assert_eq!(count_in(rows, word), wanted, "{word}");
    }
}

#[test]
fn a_syllable_matches_its_letters_and_not_the_beginning_of_another_one() {
    let gyeolje = [LETTERS_OF_GYEOL.as_slice(), &LETTERS_OF_JE];
    let cases = [
        (decomposed(&gyeolje, ".txt"), "결제", "1/1"),
        (row_of("각"), "가", "없음"),
        (decomposed(&[&LETTERS_OF_GAK], ""), "가", "없음"),
    ];
    for (row, word, wanted) in cases {
        assert_eq!(count_in(vec![row], word), wanted, "{word}");
    }
}

#[test]
fn a_word_that_is_pasted_in_its_letters_matches_its_syllables() {
    let mut world = with_the_rows(rows_of(&["결제"]));
    world.press_and_let_go(command("f"));

    world.press_and_let_go(command("v"));
    let pasted = [LETTERS_OF_GYEOL.as_slice(), &LETTERS_OF_JE].concat();
    world.give_the_clipboard(Clipboard::Text(pasted.into_iter().collect()));

    assert_eq!(count(&world), "1/1");
}

#[test]
fn matches_do_not_overlap() {
    let mut world = with_the_rows(rows_of(&["aaaaa"]));

    find(&mut world, "aa");

    assert_eq!(count(&world), "1/2");
    assert_eq!(marks(&world), [letters(0, 0..2), letters(0, 2..4)]);
}

#[test]
fn a_word_over_the_end_of_a_wrapped_row_is_marked_in_both_rows() {
    let first = format!("{}err", "x".repeat(usize::from(COLUMNS) - 3));
    let mut world = with_the_rows(vec![wrapped(&first), row_of("or and more")]);

    find(&mut world, "error");

    assert_eq!(count(&world), "1/1");
    let in_both = Selection {
        start: CellPlace { row: 0, column: 57 },
        end: CellPlace { row: 1, column: 2 },
    };
    assert_eq!(marks(&world), [in_both]);
}
