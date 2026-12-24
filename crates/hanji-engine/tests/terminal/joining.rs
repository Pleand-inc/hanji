#![cfg(test)]

use hanji_engine::terminal::{Color, Kind, Look, Place, Terminal};

use crate::reading::{after, cursor_of, ends_softly, look_at, row_of, rows_of};

const BREAK_TEST: &str = include_str!("../../unicode/18.0.0/GraphemeBreakTest.txt");
const LINES_WITHOUT_A_CONTROL: usize = 630;
const LINES_THAT_BEGIN_WITH_A_MARK: usize = 170;
const LINES_WITH_A_LATER_LETTER_THAT_JOINS_NOTHING: usize = 122;
const LINES_THAT_ARE_BOTH: usize = 20;
const MARKS_THAT_BEGIN_A_LINE: [char; 5] =
    ['\u{94D}', '\u{300}', '\u{200C}', '\u{200D}', '\u{903}'];
const LATER_LETTERS_OF_A_SYLLABLE: [char; 2] = ['\u{1160}', '\u{11A8}'];

const FARMER: &str = "\u{1F9D1}\u{200D}\u{1F33E}";
const HAN_IN_LETTERS: &str = "\u{1112}\u{1161}\u{11AB}";
const GEUL_IN_LETTERS: &str = "\u{1100}\u{1173}\u{11AF}";
const RED_HEART: &str = "\u{2764}\u{FE0F}";
const WATCH_AS_TEXT: &str = "\u{231A}\u{FE0E}";
const NOT_JOINING: &str = "\x1B[?2027l";

fn characters_of(terminal: &Terminal) -> Vec<(String, u8)> {
    (0..terminal.size().columns)
        .filter_map(|column| {
            let cell = terminal.cell(Place { row: 0, column }).unwrap();
            let text = cell.points.as_slice().iter().collect();
            match cell.kind {
                Kind::OneCell => Some((text, 1)),
                Kind::FirstOfTwo => Some((text, 2)),
                Kind::Empty | Kind::SecondOfTwo => None,
            }
        })
        .collect()
}

fn characters_after(text: &str) -> Vec<(String, u8)> {
    characters_of(&after((80, 2), text))
}

fn listed(characters: &[(&str, u8)]) -> Vec<(String, u8)> {
    characters
        .iter()
        .map(|(text, cells)| ((*text).to_owned(), *cells))
        .collect()
}

fn published_lines() -> Vec<Vec<String>> {
    BREAK_TEST
        .lines()
        .map(|line| line.split('#').next().unwrap().trim())
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.split('÷')
                .filter(|character| !character.trim().is_empty())
                .map(|character| character.split('×').map(point_of).collect())
                .collect()
        })
        .collect()
}

fn point_of(digits: &str) -> char {
    char::from_u32(u32::from_str_radix(digits.trim(), 16).unwrap()).unwrap()
}

fn begins_with_a_mark(line: &[String]) -> bool {
    line[0].starts_with(MARKS_THAT_BEGIN_A_LINE)
}

fn has_a_later_letter_that_joins_nothing(line: &[String]) -> bool {
    line.iter()
        .any(|character| character.starts_with(LATER_LETTERS_OF_A_SYLLABLE))
}

#[test]
fn one_of_each_kind_takes_its_cells() {
    for (text, cells) in [
        ("a", 1),
        ("한", 2),
        ("ㄱ", 2),
        ("Ａ", 2),
        ("😀", 2),
        ("─", 1),
        ("α", 1),
        ("e\u{301}", 1),
    ] {
        let terminal = after((80, 2), text);
        assert_eq!(characters_of(&terminal), listed(&[(text, cells)]));
        assert_eq!(cursor_of(&terminal), (1, u16::from(cells) + 1), "{text}");
    }
}

#[test]
fn a_space_of_no_width_is_dropped_and_a_soft_hyphen_takes_a_cell() {
    assert_eq!(
        characters_after("a\u{200B}b\u{AD}c"),
        listed(&[("a", 1), ("b", 1), ("\u{AD}", 1), ("c", 1)])
    );
}

#[test]
fn a_hangul_filler_is_a_blank_that_is_read_back() {
    for (filler, cells) in [("\u{3164}", 2), ("\u{FFA0}", 1), ("\u{115F}\u{1161}", 2)] {
        assert_eq!(
            characters_after(&format!("{filler}a")),
            listed(&[(filler, cells), ("a", 1)])
        );
    }
}

#[test]
fn an_emoji_of_several_code_points_is_one_character_of_two_cells() {
    for emoji in [FARMER, "\u{1F44B}\u{1F3FD}", "\u{1F1F0}\u{1F1F7}"] {
        assert_eq!(characters_after(emoji), listed(&[(emoji, 2)]));
    }
}

#[test]
fn the_published_lines_are_divided_as_the_file_divides_them_apart_from_those_with_a_dropped_point()
{
    let mut lines = published_lines();
    lines.retain(|line| !line.concat().contains(char::is_control));
    assert_eq!(lines.len(), LINES_WITHOUT_A_CONTROL);
    let count = |is_left_out: &dyn Fn(&[String]) -> bool| {
        lines.iter().filter(|line| is_left_out(line)).count()
    };
    assert_eq!(count(&begins_with_a_mark), LINES_THAT_BEGIN_WITH_A_MARK);
    assert_eq!(
        count(&has_a_later_letter_that_joins_nothing),
        LINES_WITH_A_LATER_LETTER_THAT_JOINS_NOTHING
    );
    assert_eq!(
        count(&|line| begins_with_a_mark(line) && has_a_later_letter_that_joins_nothing(line)),
        LINES_THAT_ARE_BOTH
    );
    for line in lines {
        if begins_with_a_mark(&line) || has_a_later_letter_that_joins_nothing(&line) {
            continue;
        }
        let shown: Vec<String> = characters_after(&line.concat())
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        assert_eq!(shown, line);
    }
}

#[test]
fn a_narrow_character_that_is_joined_by_a_wide_one_takes_two_cells() {
    let burning_heart = "\u{2764}\u{200D}\u{1F525}";
    assert_eq!(
        characters_after(burning_heart),
        listed(&[(burning_heart, 2)])
    );
}

#[test]
fn narrow_code_points_together_take_one_cell() {
    for text in ["n\u{303}", "a\u{308}\u{301}"] {
        assert_eq!(characters_after(text), listed(&[(text, 1)]));
    }
}

#[test]
fn a_file_name_of_macos_is_two_characters_of_three_letters_each() {
    assert_eq!(
        characters_after(&format!("{HAN_IN_LETTERS}{GEUL_IN_LETTERS}")),
        listed(&[(HAN_IN_LETTERS, 2), (GEUL_IN_LETTERS, 2)])
    );
}

#[test]
fn old_korean_letters_are_one_character_of_two_cells() {
    let syllable = "\u{1112}\u{D7B0}\u{D7CB}";
    assert_eq!(characters_after(syllable), listed(&[(syllable, 2)]));
}

#[test]
fn a_syllable_is_one_character_of_two_cells_in_both_forms() {
    for syllable in ["\u{D55C}", HAN_IN_LETTERS] {
        assert_eq!(characters_after(syllable), listed(&[(syllable, 2)]));
    }
}

#[test]
fn a_later_letter_of_a_syllable_that_joins_nothing_is_dropped() {
    assert_eq!(
        characters_after("a\u{11AB}b"),
        listed(&[("a", 1), ("b", 1)])
    );
    assert_eq!(characters_after("\u{1161}"), []);
}

#[test]
fn the_cell_that_a_narrower_character_leaves_keeps_the_look_of_the_character() {
    let terminal = after((80, 2), "\x1B[4;44m\u{231A}\x1B[m\u{FE0E}");
    assert_eq!(characters_of(&terminal), listed(&[(WATCH_AS_TEXT, 1)]));
    assert_eq!(look_at(&terminal, 1, 2), look_at(&terminal, 1, 1));
}

#[test]
fn a_selector_sets_the_width_of_its_base() {
    assert_eq!(characters_after(RED_HEART), listed(&[(RED_HEART, 2)]));
    assert_eq!(
        characters_after(WATCH_AS_TEXT),
        listed(&[(WATCH_AS_TEXT, 1)])
    );
}

#[test]
fn a_selector_after_a_letter_is_dropped() {
    for selector in ['\u{FE0F}', '\u{FE0E}'] {
        assert_eq!(
            characters_after(&format!("x{selector}")),
            listed(&[("x", 1)])
        );
    }
}

#[test]
fn text_goes_on_behind_a_character_that_got_narrower() {
    let terminal = after((80, 2), &format!("{WATCH_AS_TEXT}x"));
    assert_eq!(row_of(&terminal, 1), format!("{WATCH_AS_TEXT}x"));
    assert_eq!(cursor_of(&terminal), (1, 3));
}

#[test]
fn a_character_that_got_narrower_leaves_an_empty_cell() {
    let terminal = after((80, 2), &format!("{WATCH_AS_TEXT}\x1B[3Gx"));
    assert_eq!(row_of(&terminal, 1), format!("{WATCH_AS_TEXT}.x"));
}

#[test]
fn a_character_at_the_edge_gets_narrower_and_the_next_one_stands_beside_it() {
    let terminal = after((10, 2), "\x1B[9G\u{231A}");
    assert!(terminal.is_a_wrap_pending());
    let terminal = after((10, 2), &format!("\x1B[9G{WATCH_AS_TEXT}"));
    assert!(!terminal.is_a_wrap_pending());
    let terminal = after((10, 2), &format!("\x1B[9G{WATCH_AS_TEXT}x"));
    assert_eq!(
        rows_of(&terminal),
        [format!("........{WATCH_AS_TEXT}x"), String::new()]
    );
}

#[test]
fn a_character_that_grows_puts_the_cursor_behind_its_second_cell() {
    let terminal = after((10, 2), &format!("{RED_HEART}x"));
    assert_eq!(row_of(&terminal, 1), format!("{RED_HEART}x"));
    assert_eq!(cursor_of(&terminal), (1, 4));
    let at_the_edge = after((10, 2), &format!("\x1B[9G{RED_HEART}"));
    assert_eq!(cursor_of(&at_the_edge), (1, 10));
    assert!(at_the_edge.is_a_wrap_pending());
}

#[test]
fn a_character_that_grows_keeps_its_look_in_both_cells() {
    let terminal = after((10, 2), "\u{2764}\x1B[1;44m\u{FE0F}");
    assert_eq!(row_of(&terminal, 1), RED_HEART);
    for column in [1, 2] {
        assert_eq!(look_at(&terminal, 1, column), Look::default());
    }
    let in_the_next_row = after((10, 2), "\x1B[10G\u{2764}\x1B[1;44m\u{FE0F}");
    assert_eq!(row_of(&in_the_next_row, 2), RED_HEART);
    for column in [1, 2] {
        assert_eq!(look_at(&in_the_next_row, 2, column), Look::default());
    }
}

#[test]
fn a_character_that_grows_replaces_the_whole_character_behind_it() {
    let terminal = after((10, 2), &format!("a한b\r{RED_HEART}"));
    assert_eq!(row_of(&terminal, 1), format!("{RED_HEART}.b"));
}

#[test]
fn a_character_that_grows_while_characters_are_inserted_pushes_the_rest_on() {
    let terminal = after((10, 2), &format!("ab\r\x1B[4h{RED_HEART}"));
    assert_eq!(row_of(&terminal, 1), format!("{RED_HEART}ab"));
}

#[test]
fn a_character_that_grows_keeps_its_look_and_the_marks_of_its_neighbors() {
    let text = "e\u{301}\x1B[31m\u{2764}\x1B[32m\u{FE0F}n\u{303}";
    let terminal = after((10, 2), text);
    assert_eq!(row_of(&terminal, 1), format!("e\u{301}{RED_HEART}n\u{303}"));
    for column in [2, 3] {
        assert_eq!(
            look_at(&terminal, 1, column).text,
            Color::OfThePalette(1),
            "{column}"
        );
    }
    assert_eq!(look_at(&terminal, 1, 4).text, Color::OfThePalette(2));
}

#[test]
fn a_character_that_grows_in_the_last_column_moves_to_the_next_row_with_its_look() {
    let terminal = after((10, 2), "\x1B[10G\x1B[31m\u{2764}\x1B[32m\u{FE0F}");
    assert_eq!(rows_of(&terminal), ["", RED_HEART]);
    assert!(ends_softly(&terminal, 1));
    assert_eq!(cursor_of(&terminal), (2, 3));
    assert_eq!(look_at(&terminal, 2, 1).text, Color::OfThePalette(1));
}

#[test]
fn a_character_in_the_last_column_does_not_grow_while_wrapping_is_off() {
    let terminal = after((10, 2), &format!("\x1B[?7l\x1B[10G{RED_HEART}"));
    assert_eq!(rows_of(&terminal), [".........\u{2764}", ""]);
    assert_eq!(cursor_of(&terminal), (1, 10));
}

#[test]
fn a_program_that_turned_the_joining_off_counts_code_points_until_it_turns_it_on() {
    let apart = [("\u{1F9D1}\u{200D}", 2), ("\u{1F33E}", 2)];
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}{FARMER}")),
        listed(&apart)
    );
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}{FARMER}\x1B[?2027h{FARMER}")),
        listed(&[apart[0], apart[1], (FARMER, 2)])
    );
}

#[test]
fn a_selector_changes_no_width_while_the_joining_is_off() {
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}{RED_HEART}{WATCH_AS_TEXT}")),
        listed(&[(RED_HEART, 1), (WATCH_AS_TEXT, 2)])
    );
}

#[test]
fn a_selector_joins_a_character_that_is_no_base_for_it_while_the_joining_is_off() {
    let characters = [("\u{1F33E}\u{FE0E}", 2), ("x\u{FE0F}", 1)];
    assert_eq!(
        characters_after(&format!(
            "{NOT_JOINING}{}{}",
            characters[0].0, characters[1].0
        )),
        listed(&characters)
    );
}

#[test]
fn a_character_from_before_the_joining_was_on_changes_its_width_by_the_next_code_point_alone() {
    for (character, later, cells) in [
        (RED_HEART, "\u{301}", 1),
        (WATCH_AS_TEXT, "\u{301}", 2),
        (RED_HEART, "\u{200D}\u{1F525}", 2),
        ("\u{2764}", "\u{FE0F}", 2),
    ] {
        let joined = format!("{character}{later}");
        assert_eq!(
            characters_after(&format!("{NOT_JOINING}{character}\x1B[?2027h{later}")),
            listed(&[(&joined, cells)])
        );
    }
}

#[test]
fn the_letters_of_a_syllable_are_one_character_while_the_joining_is_off() {
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}{HAN_IN_LETTERS}")),
        listed(&[(HAN_IN_LETTERS, 2)])
    );
}

#[test]
fn a_skin_tone_takes_its_own_cells_while_the_joining_is_off() {
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}\u{1F44B}\u{1F3FD}")),
        listed(&[("\u{1F44B}", 2), ("\u{1F3FD}", 2)])
    );
}

#[test]
fn what_shows_nothing_is_dropped_while_the_joining_is_off() {
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}\u{301}\u{1161}a\u{200B}b\u{2060}c")),
        listed(&[("a", 1), ("b", 1), ("c", 1)])
    );
}

#[test]
fn a_mark_joins_the_character_before_it_while_the_joining_is_off() {
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}e\u{301}x")),
        listed(&[("e\u{301}", 1), ("x", 1)])
    );
}

#[test]
fn a_soft_hyphen_takes_a_cell_while_the_joining_is_off() {
    assert_eq!(
        characters_after(&format!("{NOT_JOINING}a\u{AD}b")),
        listed(&[("a", 1), ("\u{AD}", 1), ("b", 1)])
    );
}

#[test]
fn the_joining_stays_off_on_the_other_screen_and_back_on_the_first() {
    let apart = listed(&[("\u{1F9D1}\u{200D}", 2), ("\u{1F33E}", 2)]);
    for switches in ["\x1B[?1049h", "\x1B[?1049h\x1B[?1049l"] {
        assert_eq!(
            characters_after(&format!("{NOT_JOINING}{switches}{FARMER}")),
            apart
        );
    }
}

#[test]
fn a_full_reset_turns_the_joining_on_and_a_soft_one_leaves_it_off() {
    let cells_after = |reset: &str| {
        let text = format!("{NOT_JOINING}{reset}{FARMER}");
        cursor_of(&after((80, 2), &text)).1 - 1
    };
    assert_eq!(cells_after("\x1Bc"), 2);
    assert_eq!(cells_after("\x1B[!p"), 4);
}

#[test]
fn a_character_holds_16_code_points_and_the_next_one_stands_behind_it() {
    let text = format!("a{}b", "\u{301}".repeat(1_000));
    assert_eq!(
        characters_after(&text),
        listed(&[(&format!("a{}", "\u{301}".repeat(15)), 1), ("b", 1)])
    );
}

#[test]
fn a_mark_without_a_character_before_it_is_dropped() {
    for (text, row) in [
        ("\u{301}", ""),
        ("\u{903}", ""),
        ("\u{1F3FD}", ""),
        ("\x1B[5G\u{301}", ""),
        ("a\x1B[5G\u{301}", "a"),
    ] {
        let terminal = after((10, 2), text);
        assert_eq!(row_of(&terminal, 1), row, "{text:?}");
    }
}

#[test]
fn a_mark_joins_the_character_in_the_last_column() {
    for mode in ["", "\x1B[?7l"] {
        let terminal = after((10, 2), &format!("{mode}abcdefghij\u{301}"));
        assert_eq!(rows_of(&terminal), ["abcdefghij\u{301}", ""], "{mode:?}");
    }
}

#[test]
fn a_mark_leaves_the_line_whole_on_both_sides_of_the_wrap() {
    let line = "abcdefghijkl";
    let terminal = after((10, 2), &format!("{line}\x1B[2G\u{301}\x1B[1;10H\u{301}"));
    assert_eq!(rows_of(&terminal), ["abcdefghi\u{301}j", "k\u{301}l"]);
    assert!(ends_softly(&terminal, 1));
}

#[test]
fn a_character_is_repeated_with_what_joined_it() {
    for (text, row) in [
        ("e\u{301}\x1B[2b".to_owned(), "e\u{301}".repeat(3)),
        (format!("{RED_HEART}\x1B[1b"), RED_HEART.repeat(2)),
        ("ab\x08\u{301}\x1B[b".to_owned(), "a\u{301}".repeat(2)),
    ] {
        assert_eq!(row_of(&after((10, 2), &text), 1), row, "{text:?}");
    }
}
