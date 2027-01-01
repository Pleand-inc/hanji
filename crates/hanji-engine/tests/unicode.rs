#![cfg(test)]

use std::collections::BTreeSet;

use hanji_engine::unicode::{
    Form, cells_alone, cells_of, form_of, is_dropped_alone, joins, takes_a_selector,
};

const EAST_ASIAN_WIDTH: &str = include_str!("../unicode/18.0.0/EastAsianWidth.txt");
const EMOJI_DATA: &str = include_str!("../unicode/18.0.0/emoji-data.txt");
const EMOJI_VARIATIONS: &str = include_str!("../unicode/18.0.0/emoji-variation-sequences.txt");
const DERIVED_PROPERTIES: &str = include_str!("../unicode/18.0.0/DerivedCoreProperties.txt");
const BREAK_PROPERTY: &str = include_str!("../unicode/18.0.0/GraphemeBreakProperty.txt");
const BREAK_TEST: &str = include_str!("../unicode/18.0.0/GraphemeBreakTest.txt");
const LINES_OF_THE_BREAK_TEST: usize = 853;

const FARMER: &str = "\u{1F9D1}\u{200D}\u{1F33E}";
const HAN_IN_LETTERS: &str = "\u{1112}\u{1161}\u{11AB}";

fn number_of(digits: &str) -> u32 {
    u32::from_str_radix(digits.trim(), 16).unwrap()
}

fn content_of(line: &str) -> &str {
    line.split('#').next().unwrap().trim()
}

fn listed(file: &str, value: &str) -> BTreeSet<char> {
    let found: BTreeSet<char> = file
        .lines()
        .filter_map(|line| content_of(line).split_once(';'))
        .filter(|(_, listed_value)| listed_value.trim() == value)
        .flat_map(|(range, _)| {
            let (first, last) = range.split_once("..").unwrap_or((range, range));
            number_of(first)..=number_of(last)
        })
        .filter_map(char::from_u32)
        .collect();
    assert!(!found.is_empty(), "nothing is listed as {value}");
    found
}

fn listed_as_any(file: &str, values: &[&str]) -> BTreeSet<char> {
    values
        .iter()
        .flat_map(|value| listed(file, value))
        .collect()
}

fn all_for_which(holds: impl Fn(char) -> bool) -> BTreeSet<char> {
    (char::MIN..=char::MAX)
        .filter(|character| holds(*character))
        .collect()
}

fn clusters_of(characters: &[char]) -> Vec<String> {
    let mut clusters = Vec::new();
    let mut open = Vec::new();
    for character in characters {
        if !open.is_empty() && !joins(&open, *character) {
            clusters.push(open.iter().collect());
            open.clear();
        }
        open.push(*character);
    }
    clusters.push(open.iter().collect());
    clusters
}

fn characters_of(text: &str) -> Vec<char> {
    text.chars().collect()
}

fn clusters_with_cells(text: &str) -> Vec<(String, u8)> {
    clusters_of(&characters_of(text))
        .into_iter()
        .map(|cluster| {
            let cells = cells_of(&characters_of(&cluster));
            (cluster, cells)
        })
        .collect()
}

fn one_character(text: &str, cells: u8) -> Vec<(String, u8)> {
    vec![(text.to_owned(), cells)]
}

fn cells_of_each(text: &str) -> Vec<u8> {
    text.chars().map(cells_alone).collect()
}

#[test]
fn one_of_each_kind_has_its_width() {
    assert_eq!(cells_of_each("a한ㄱＡ😀─α"), [1, 2, 2, 2, 2, 1, 1]);
    assert_eq!(
        clusters_with_cells("e\u{301}"),
        one_character("e\u{301}", 1)
    );
}

#[test]
fn the_code_points_of_two_cells_are_those_of_the_published_tables() {
    let mut wide = listed_as_any(EAST_ASIAN_WIDTH, &["W", "F"]);
    wide.extend(listed(EMOJI_DATA, "Emoji_Presentation"));
    let taking_cells = all_for_which(|character| cells_alone(character) > 0);
    let of_two_cells = all_for_which(|character| cells_alone(character) == 2);
    assert_eq!(of_two_cells, &wide & &taking_cells);
}

#[test]
fn the_code_points_of_no_cells_join_the_character_before_or_are_dropped() {
    let mut without_cells =
        listed_as_any(BREAK_PROPERTY, &["Extend", "ZWJ", "SpacingMark", "V", "T"]);
    without_cells.extend(all_for_which(is_dropped_alone));
    let emoji = listed(EMOJI_DATA, "Emoji_Presentation");
    assert_eq!(
        all_for_which(|character| cells_alone(character) == 0),
        &without_cells - &emoji
    );
}

#[test]
fn the_ignorable_code_points_are_dropped_apart_from_four() {
    let mut dropped = listed(DERIVED_PROPERTIES, "Default_Ignorable_Code_Point");
    for shown in ['\u{AD}', '\u{115F}', '\u{3164}', '\u{FFA0}'] {
        assert!(dropped.remove(&shown));
    }
    assert_eq!(all_for_which(is_dropped_alone), dropped);
}

#[test]
fn a_space_of_no_width_is_dropped_and_a_soft_hyphen_takes_a_cell() {
    assert!(is_dropped_alone('\u{200B}'));
    assert!(!joins(&['a'], '\u{200B}'));
    assert_eq!(cells_of_each("\u{200B}\u{AD}"), [0, 1]);
}

#[test]
fn the_hangul_fillers_are_blanks_of_their_listed_width() {
    assert_eq!(
        clusters_with_cells("\u{3164}a"),
        [("\u{3164}".to_owned(), 2), ("a".to_owned(), 1)]
    );
    assert_eq!(
        clusters_with_cells("\u{FFA0}b"),
        [("\u{FFA0}".to_owned(), 1), ("b".to_owned(), 1)]
    );
    assert_eq!(
        clusters_with_cells("\u{115F}\u{1161}c"),
        [("\u{115F}\u{1161}".to_owned(), 2), ("c".to_owned(), 1)]
    );
}

#[test]
fn an_emoji_of_several_code_points_is_one_character_of_two_cells() {
    for emoji in [FARMER, "\u{1F44B}\u{1F3FD}", "\u{1F1F0}\u{1F1F7}"] {
        assert_eq!(clusters_with_cells(emoji), one_character(emoji, 2));
    }
}

#[test]
fn each_line_of_the_published_test_is_divided_where_the_file_divides_it() {
    let lines: Vec<&str> = BREAK_TEST
        .lines()
        .map(content_of)
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(lines.len(), LINES_OF_THE_BREAK_TEST);
    for line in lines {
        let published: Vec<String> = line
            .split('÷')
            .filter(|cluster| !cluster.trim().is_empty())
            .map(|cluster| {
                cluster
                    .split('×')
                    .map(|digits| char::from_u32(number_of(digits)).unwrap())
                    .collect()
            })
            .collect();
        let characters = characters_of(&published.concat());
        assert_eq!(clusters_of(&characters), published, "{line}");
    }
}

#[test]
fn nothing_joins_where_no_character_stands() {
    assert!(!joins(&[], '\u{301}'));
    assert_eq!(cells_of(&[]), 0);
}

#[test]
fn a_narrow_character_that_is_joined_by_a_wide_one_takes_two_cells() {
    let burning_heart = "\u{2764}\u{200D}\u{1F525}";
    assert_eq!(cells_of(&['\u{2764}']), 1);
    assert_eq!(
        clusters_with_cells(burning_heart),
        one_character(burning_heart, 2)
    );
}

#[test]
fn a_skin_tone_is_wide_by_itself_and_widens_a_narrow_hand() {
    let pointing_hand = "\u{261D}\u{1F3FD}";
    assert_eq!(cells_of_each(pointing_hand), [1, 2]);
    assert_eq!(
        clusters_with_cells(pointing_hand),
        one_character(pointing_hand, 2)
    );
}

#[test]
fn narrow_code_points_together_take_one_cell() {
    for text in ["n\u{303}", "a\u{308}\u{301}", "\u{915}\u{903}"] {
        assert_eq!(clusters_with_cells(text), one_character(text, 1));
    }
}

#[test]
fn a_file_name_of_macos_is_two_characters_of_three_letters_each() {
    assert_eq!(
        clusters_with_cells("\u{1112}\u{1161}\u{11AB}\u{1100}\u{1173}\u{11AF}"),
        [
            (HAN_IN_LETTERS.to_owned(), 2),
            ("\u{1100}\u{1173}\u{11AF}".to_owned(), 2)
        ]
    );
}

#[test]
fn old_korean_letters_are_one_character_of_two_cells() {
    let syllable = "\u{1112}\u{D7B0}\u{D7CB}";
    assert_eq!(clusters_with_cells(syllable), one_character(syllable, 2));
}

#[test]
fn a_syllable_is_one_character_of_two_cells_in_both_forms() {
    for syllable in ["\u{D55C}", HAN_IN_LETTERS] {
        assert_eq!(clusters_with_cells(syllable), one_character(syllable, 2));
    }
}

#[test]
fn a_letter_of_a_syllable_that_joins_nothing_takes_a_cell() {
    assert_eq!(
        clusters_with_cells("a\u{11AB}"),
        [("a".to_owned(), 1), ("\u{11AB}".to_owned(), 1)]
    );
}

#[test]
fn a_selector_sets_the_width_of_its_base() {
    assert_eq!(cells_of(&['\u{2764}', '\u{FE0F}']), 2);
    assert_eq!(cells_of(&['\u{231A}', '\u{FE0E}']), 1);
}

#[test]
fn a_selector_after_another_code_point_changes_no_width() {
    assert_eq!(cells_of(&['x', '\u{FE0F}']), 1);
    assert_eq!(cells_of(&['한', '\u{FE0E}']), 2);
}

#[test]
fn the_bases_of_the_selectors_are_the_published_ones() {
    let published: BTreeSet<char> = EMOJI_VARIATIONS
        .lines()
        .filter_map(|line| content_of(line).split_once(' '))
        .map(|(base, _)| char::from_u32(number_of(base)).unwrap())
        .collect();
    assert!(!published.contains(&'x'));
    assert_eq!(all_for_which(takes_a_selector), published);
}

#[test]
fn a_base_alone_has_the_form_that_unicode_publishes_for_it() {
    let emoji_by_default = listed(EMOJI_DATA, "Emoji_Presentation");
    for base in all_for_which(takes_a_selector) {
        let published = if emoji_by_default.contains(&base) {
            Form::Emoji
        } else {
            Form::Text
        };
        assert_eq!(form_of(&[base]), Some(published), "{base}");
    }
}

#[test]
fn a_selector_sets_the_form_of_its_base() {
    for base in ['\u{2764}', '\u{231A}'] {
        assert_eq!(form_of(&[base, '\u{FE0E}']), Some(Form::Text));
        assert_eq!(form_of(&[base, '\u{FE0F}']), Some(Form::Emoji));
    }
}

#[test]
fn a_base_is_an_emoji_in_an_emoji_of_several_characters() {
    let colors_of_the_skin = '\u{1F3FB}'..='\u{1F3FF}';
    for color in colors_of_the_skin {
        assert_eq!(form_of(&['\u{261D}', color]), Some(Form::Emoji));
    }
    for cluster in [
        &['\u{2764}', '\u{FE0F}', '\u{200D}', '\u{1F525}'][..],
        &['\u{2764}', '\u{200D}', '\u{1F525}'],
        &['1', '\u{FE0F}', '\u{20E3}'],
    ] {
        assert_eq!(form_of(cluster), Some(Form::Emoji), "{cluster:?}");
    }
}

#[test]
fn what_has_no_two_forms_or_a_mark_behind_it_has_no_form() {
    for cluster in [
        &[][..],
        &['x'],
        &['x', '\u{FE0E}'],
        &['1', '\u{20E3}'],
        &['\u{2764}', '\u{0301}'],
    ] {
        assert_eq!(form_of(cluster), None, "{cluster:?}");
    }
}

#[test]
fn a_program_that_counts_code_points_finds_the_width_of_each() {
    assert_eq!(cells_of_each("\u{2764}\u{FE0F}"), [1, 0]);
    assert_eq!(cells_of_each("\u{231A}\u{FE0E}"), [2, 0]);
    assert_eq!(cells_of_each(FARMER), [2, 0, 2]);
    assert_eq!(cells_of_each(HAN_IN_LETTERS), [2, 0, 0]);
}
