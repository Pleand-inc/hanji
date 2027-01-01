#![cfg(test)]

use hanji_app::lines_of_an_answer::{broken_and_cut, cut_after_letters};

const COLUMNS: usize = 56;
const MOST_BYTES: usize = 4_096;

fn lines_of(text: &str) -> Vec<String> {
    broken_and_cut(&[text.to_owned()])
}

#[test]
fn a_line_is_broken_at_the_last_space_that_fits() {
    let first = format!("{} {}", "a".repeat(30), "b".repeat(25));
    let whole = lines_of(&first);
    let broken = lines_of(&format!("{first}c"));

    assert_eq!(first.len(), COLUMNS);
    assert_eq!(whole, [first]);
    assert_eq!(broken, ["a".repeat(30), format!("{}c", "b".repeat(25))]);
}

#[test]
fn a_word_that_is_longer_than_a_line_is_broken_between_its_letters() {
    let of_latin = lines_of(&"a".repeat(100));
    let of_hangul = lines_of(&"가".repeat(100));
    let of_pictures = lines_of(&"🙂".repeat(60));
    let after_a_word = lines_of(&format!("b {}", "a".repeat(60)));

    assert_eq!(of_latin, ["a".repeat(COLUMNS), "a".repeat(44)]);
    let counts: Vec<_> = of_hangul.iter().map(|line| line.chars().count()).collect();
    assert_eq!(counts, [28, 28, 28, 16]);
    assert_eq!(of_pictures, [28, 28, 4].map(|count| "🙂".repeat(count)));
    assert_eq!(
        after_a_word,
        ["b".to_owned(), "a".repeat(COLUMNS), "a".repeat(4)]
    );
}

#[test]
fn a_syllable_in_two_signs_is_one_letter_that_is_not_broken() {
    let syllable = "\u{1112}\u{1161}";

    let lines = lines_of(&syllable.repeat(29));

    assert_eq!(lines, [syllable.repeat(28), syllable.to_owned()]);
}

#[test]
fn several_spaces_in_a_string_stay() {
    assert_eq!(lines_of("\"a   b\""), ["\"a   b\""]);
}

#[test]
fn lines_of_4_kib_stand_whole_and_longer_ones_are_cut_together() {
    let whole = ["a".repeat(MOST_BYTES - 1), "b".to_owned()];
    let longer = ["a".repeat(MOST_BYTES), "b".repeat(10), "c".to_owned()];

    let of_the_whole = broken_and_cut(&whole).concat();
    let of_the_longer = broken_and_cut(&longer).concat();

    assert_eq!(of_the_whole, whole.concat());
    assert!(of_the_longer.ends_with("b…"));
    assert!(of_the_longer.len() <= MOST_BYTES + 2 * '…'.len_utf8());
}

#[test]
fn what_is_said_is_cut_after_its_last_letter() {
    assert_eq!(cut_after_letters("가나다", 3), "가나다");
    assert_eq!(cut_after_letters("가나다라", 3), "가나다…");
}
