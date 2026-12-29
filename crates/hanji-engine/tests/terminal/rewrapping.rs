#![cfg(test)]

use std::thread;

use hanji_engine::terminal::{Color, Kind, Look, ScreenInUse, Terminal};

use crate::history::{cells_of, change, every_line_of, history_of, rows_that_left};
use crate::reading::{
    after, cursor_of, ends_softly, look_at, row_of, rows_in, rows_of, terminal_of, to,
};

const MOST_STEPS: usize = 6;
const FIRST_SIZE: (u16, u16) = (3, 2);

fn letters(count: usize) -> String {
    ('a'..='z').cycle().take(count).collect()
}

fn lines_of_100_letters(count: usize) -> Vec<String> {
    (1..=count).map(|number| format!("{number:0100}")).collect()
}

fn divided(line: &str, columns: usize) -> Vec<String> {
    let letters: Vec<char> = line.chars().collect();
    letters
        .chunks(columns)
        .map(|row| row.iter().collect())
        .collect()
}

fn halves_of(lines: &[String]) -> Vec<String> {
    lines.iter().flat_map(|line| divided(line, 50)).collect()
}

#[test]
fn a_long_line_is_divided_at_the_new_width_and_joined_again() {
    let line = letters(150);
    let mut terminal = after((100, 24), &format!("{line}\r\nend"));
    change(&mut terminal, 50, 24);
    assert_eq!(rows_in(&terminal, 1, 3), divided(&line, 50));
    assert_eq!(rows_in(&terminal, 4, 5), ["end", ""]);
    change(&mut terminal, 100, 24);
    assert_eq!(rows_in(&terminal, 1, 2), divided(&line, 100));
    assert_eq!(rows_in(&terminal, 3, 4), ["end", ""]);
}

#[test]
fn a_line_in_the_history_and_on_the_screen_keeps_its_text_its_looks_and_its_links() {
    let written_cells = |terminal: &Terminal| -> Vec<_> {
        let left = rows_that_left(terminal);
        let screen = (0..terminal.size().rows).filter_map(|row| terminal.row(row));
        left.iter()
            .chain(screen)
            .flat_map(|row| cells_of(terminal, row))
            .filter(|(kind, ..)| *kind != Kind::Empty)
            .collect()
    };
    let text = format!(
        "{}\x1B[31m\x1B]8;;https://example.com\x1B\\{}\x1B]8;;\x1B\\\x1B[4m한글e\u{301}{}",
        letters(17),
        letters(20),
        letters(19)
    );
    let mut terminal = after((10, 3), &text);
    assert!(terminal.last_row_of_the_history_goes_on());
    let before = written_cells(&terminal);
    for columns in [7, 25, 4, 100, 10] {
        change(&mut terminal, columns, 3);
        assert_eq!(written_cells(&terminal), before, "{columns}");
        assert_eq!(every_line_of(&terminal).len(), 1, "{columns}");
    }
}

#[test]
fn lines_of_the_history_are_wrapped_again() {
    let mut terminal = after((10, 1), "a한글\r\nabcdef\r\n");
    change(&mut terminal, 4, 1);
    assert_eq!(history_of(&terminal), ["a한", "글", "abcd", "ef"]);
    change(&mut terminal, 10, 1);
    assert_eq!(history_of(&terminal), ["a한글", "abcdef"]);
}

#[test]
fn rows_come_back_from_the_history_at_the_new_width() {
    let mut terminal = after((4, 3), "1\r\nabcdefgh\r\nijklmnop");
    assert_eq!(history_of(&terminal), ["1", "abcd"]);
    change(&mut terminal, 8, 3);
    assert_eq!(terminal.count_of_rows_of_the_history(), 0);
    assert_eq!(rows_of(&terminal), ["1", "abcdefgh", "ijklmnop"]);
}

#[test]
fn a_character_of_two_cells_goes_to_the_next_row_and_leaves_no_gap_when_it_comes_back() {
    let mut terminal = after((10, 24), "a한글");
    change(&mut terminal, 4, 24);
    assert_eq!(rows_in(&terminal, 1, 2), ["a한", "글"]);
    assert_eq!(
        terminal.row(0).unwrap().cells().last().unwrap().kind(),
        Kind::Empty
    );
    assert!(ends_softly(&terminal, 1));
    change(&mut terminal, 10, 24);
    assert_eq!(rows_in(&terminal, 1, 2), ["a한글", ""]);
}

#[test]
fn empty_cells_between_the_text_of_a_line_stay() {
    let mut terminal = after((10, 24), "a\x1B[6Cb");
    change(&mut terminal, 4, 24);
    assert_eq!(rows_in(&terminal, 1, 2), ["a", "...b"]);
    change(&mut terminal, 10, 24);
    assert_eq!(rows_in(&terminal, 1, 2), ["a......b", ""]);
}

#[test]
fn the_cursor_stays_on_its_character() {
    let text = format!("{}{}", letters(150), to(2, 20));
    let mut terminal = after((100, 24), &text);
    change(&mut terminal, 50, 24);
    assert_eq!(cursor_of(&terminal), (3, 20));
}

#[test]
fn the_last_row_stays_the_last_when_it_is_in_use() {
    let lines = lines_of_100_letters(24);
    let mut terminal = after((100, 24), &lines.join("\r\n"));
    change(&mut terminal, 50, 24);
    assert_eq!(rows_of(&terminal), halves_of(&lines[12..]));
    assert_eq!(history_of(&terminal), halves_of(&lines[..12]));
}

#[test]
fn the_first_row_stays_the_first_when_the_last_is_empty() {
    let lines = lines_of_100_letters(3);
    let mut terminal = after((100, 24), &lines.join("\r\n"));
    change(&mut terminal, 50, 24);
    assert_eq!(rows_in(&terminal, 1, 6), halves_of(&lines));
    assert_eq!(terminal.count_of_rows_of_the_history(), 0);
}

#[test]
fn the_first_row_stays_the_first_when_empty_cells_stand_before_its_text() {
    let mut terminal = after((4, 3), "\x1B[4Ga\r\n");
    change(&mut terminal, 3, 3);
    assert_eq!(rows_of(&terminal), ["", "a", ""]);
    assert_eq!(cursor_of(&terminal), (3, 1));
    assert_eq!(terminal.count_of_rows_of_the_history(), 0);
}

#[test]
fn a_cursor_whose_character_left_the_screen_goes_to_row_1() {
    let lines = lines_of_100_letters(24);
    for (put, cursor) in [(to(1, 30), (1, 30)), (format!("{}x", to(1, 100)), (1, 50))] {
        let mut terminal = after((100, 24), &format!("{}{put}", lines.join("\r\n")));
        change(&mut terminal, 50, 24);
        assert_eq!(cursor_of(&terminal), cursor);
        assert!(!terminal.is_a_wrap_pending());
        assert_eq!(history_of(&terminal)[0], halves_of(&lines)[0]);
    }
}

#[test]
fn the_last_row_stays_the_last_when_it_holds_the_cursor_alone() {
    let lines = lines_of_100_letters(3);
    let text = format!("{}{}", lines.join("\r\n"), to(24, 1));
    let mut terminal = after((100, 24), &text);
    change(&mut terminal, 50, 24);
    assert_eq!(cursor_of(&terminal), (24, 1));
    assert_eq!(history_of(&terminal), halves_of(&lines)[..3]);
}

#[test]
fn the_last_row_stays_the_last_when_it_holds_text_and_not_the_cursor() {
    let line = letters(100);
    let text = format!("{line}{}end{}", to(24, 1), to(2, 1));
    let mut terminal = after((100, 24), &text);
    change(&mut terminal, 50, 24);
    assert_eq!(row_of(&terminal, 24), "end");
    assert_eq!(history_of(&terminal), divided(&line, 50)[..1]);
}

#[test]
fn a_cursor_behind_the_text_keeps_its_cell_of_the_line() {
    let mut terminal = after((100, 24), &format!("abc{}", to(1, 60)));
    change(&mut terminal, 50, 24);
    assert_eq!(cursor_of(&terminal), (2, 10));
    change(&mut terminal, 100, 24);
    assert_eq!(cursor_of(&terminal), (1, 60));
    assert_eq!(rows_in(&terminal, 1, 2), ["abc", ""]);
}

#[test]
fn text_goes_on_behind_the_character_after_which_a_wrap_was_pending() {
    let mut terminal = after((10, 24), "abcdefghij");
    change(&mut terminal, 20, 24);
    terminal.take(b"x");
    assert_eq!(row_of(&terminal, 1), "abcdefghijx");
}

#[test]
fn empty_cells_with_a_background_are_wrapped_with_their_line() {
    let text = format!("{}\x1B[44m\x1B[K\x1B[m\r\nend", letters(10));
    let mut terminal = after((100, 24), &text);
    let content = |terminal: &Terminal| -> Vec<_> {
        (0..24)
            .filter_map(|row| terminal.row(row))
            .map(|row| cells_of(terminal, row))
            .collect()
    };
    let before = content(&terminal);
    change(&mut terminal, 50, 24);
    let blue_cells = (1..=2)
        .flat_map(|row| (1..=50).map(move |column| (row, column)))
        .filter(|(row, column)| look_at(&terminal, *row, *column).background == BLUE)
        .count();
    assert_eq!(blue_cells, 90);
    assert_eq!(rows_in(&terminal, 1, 3), [&letters(10), "", "end"]);
    change(&mut terminal, 100, 24);
    assert_eq!(content(&terminal), before);
}

const BLUE: Color = Color::OfThePalette(4);

fn first_line_after(size: (u16, u16), text: &str, columns: u16) -> (Terminal, String) {
    let mut terminal = after(size, text);
    change(&mut terminal, columns, 3);
    let line = every_line_of(&terminal).concat();
    (terminal, line)
}

#[test]
fn a_gap_that_a_narrower_character_filled_is_a_cell_of_its_line() {
    let watch_as_text = "\u{231A}\u{FE0E}";
    for rows in [3, 1] {
        for (text, line) in [
            (
                format!("abcd{watch_as_text}"),
                format!("abcd.{watch_as_text}"),
            ),
            ("abcd한\rx".to_owned(), "abcd.x".to_owned()),
            ("abcd한\r글".to_owned(), "abcd글".to_owned()),
        ] {
            assert_eq!(first_line_after((5, rows), &text, 10).1, line, "{rows}");
        }
    }
}

#[test]
fn a_gap_that_a_narrower_character_filled_stays_a_cell_on_the_screen_and_not_in_the_history() {
    for (rows, line) in [(3, "abcd.한"), (1, "abcd한")] {
        let (_, joined) = first_line_after((5, rows), "abcd한\rx\r한", 10);
        assert_eq!(joined, line, "{rows}");
    }
}

#[test]
fn a_gap_stays_one_when_a_pending_wrap_behind_it_brings_a_wide_character() {
    let pending_behind_the_gap = "\x1B[1;5Hx\x1B7\x1B[1;1H\x1B[2Kabcd한\x1B8";
    for (written, line) in [
        ("글", "abcd글"),
        ("\u{1F1F7}", "abcd\u{1F1F7}"),
        ("\x1B[4h글", "abcd글한"),
    ] {
        let text = format!("{pending_behind_the_gap}{written}");
        assert_eq!(first_line_after((5, 3), &text, 10).1, line, "{written}");
    }
}

#[test]
fn a_gap_is_a_cell_once_a_pending_wrap_behind_it_brought_a_narrower_character_into_an_empty_row() {
    let pending_behind_the_gap_in_the_last_row_of_the_region =
        "\x1B[2;5Hx\x1B7\x1B[2;1H\x1B[2Kabcd한\x1B[1;2r\x1B8";
    for narrower in ["x", "\u{E9}", "\x1B[4hx\x1B[4l"] {
        let text = format!("{pending_behind_the_gap_in_the_last_row_of_the_region}{narrower}\r한");
        let (terminal, _) = first_line_after((5, 3), &text, 10);
        assert_eq!(row_of(&terminal, 2), "abcd.한", "{narrower}");
    }
}

#[test]
fn a_gap_keeps_its_look_when_a_pending_wrap_behind_it_brings_a_wide_character() {
    let text = "\x1B[1;5Hx\x1B7\x1B[1;1H\x1B[2Kabcd\x1B[4;31m한\x1B8글";
    let terminal = after((5, 3), text);
    let red_and_underlined = look_at(&after((5, 1), "\x1B[4;31mx"), 1, 1);
    assert_eq!(look_at(&terminal, 1, 5), red_and_underlined);
    assert_eq!(look_at(&terminal, 2, 1), Look::default());
}

#[test]
fn a_gap_that_became_a_cell_keeps_its_look() {
    for rows in [3, 1] {
        let text = "\x1B[4;44mabcd한\r\x1B[mx";
        let (terminal, _) = first_line_after((5, rows), text, 10);
        assert_eq!(look_at(&terminal, 1, 5), look_at(&terminal, 1, 4), "{rows}");
        assert_eq!(look_at(&terminal, 1, 5).background, BLUE, "{rows}");
    }
}

fn looks_of_the_last_cell_and_the_next_character(terminal: &Terminal) -> [Look; 2] {
    let left = rows_that_left(terminal);
    let screen = (0..terminal.size().rows).filter_map(|row| terminal.row(row));
    let cells: Vec<_> = left
        .iter()
        .chain(screen)
        .map(|row| cells_of(terminal, row))
        .collect();
    [cells[0].last().unwrap().2, cells[1][0].2]
}

#[test]
fn a_cell_that_a_wide_character_leaves_empty_at_another_width_has_the_look_of_that_character() {
    let red_and_underlined_on_blue = after((1_000, 1), "\x1B[4;31;44mx");
    let look = look_at(&red_and_underlined_on_blue, 1, 1);
    let line = "abc\x1B[4;31;44m한\x1B[mxyz";
    for (text, rows) in [
        (line.to_owned(), 3),
        (line.to_owned(), 1),
        (format!("{line}\r\n"), 1),
        (format!("{line}\r\n"), 3),
    ] {
        let mut terminal = after((10, 1), &text);
        change(&mut terminal, 4, rows);
        assert_eq!(
            looks_of_the_last_cell_and_the_next_character(&terminal),
            [look; 2],
            "{text:?} {rows}"
        );
    }
}

#[test]
fn a_row_of_a_line_that_was_wrapped_again_keeps_the_look_of_its_last_cell_when_the_next_one_goes() {
    let mut terminal = after((10, 1), "abc\x1B[4;31m한\x1B[mxyz\r\n");
    change(&mut terminal, 4, 1);
    let look = look_at(&after((10, 1), "\x1B[4;31mx"), 1, 1);
    for rows in [3, 1, 3, 4] {
        change(&mut terminal, 4, rows);
        let read_back = Terminal::read_the_state(&terminal.write_the_state().unwrap()).unwrap();
        for terminal in [&terminal, &read_back] {
            assert_eq!(
                looks_of_the_last_cell_and_the_next_character(terminal),
                [look; 2],
                "{rows}"
            );
        }
    }
}

#[test]
fn a_cell_that_was_left_empty_by_a_character_that_is_gone_keeps_its_look_in_its_own_row_alone() {
    for text in [
        "abcd\x1B[4;31m한\r\x1B[m글",
        "abcd한\r\x1B[4;31m글",
        "abcd\x1B[4m한\r\x1B[24;31m글",
    ] {
        let on_the_screen = looks_of_the_last_cell_and_the_next_character(&after((5, 2), text));
        assert_ne!(on_the_screen[0], on_the_screen[1], "{text:?}");
        for rows in [2, 1] {
            let mut terminal = after((5, rows), &format!("{text}\x1B[m\r\n"));
            assert_eq!(
                looks_of_the_last_cell_and_the_next_character(&terminal),
                on_the_screen,
                "{text:?} {rows}"
            );
            for columns in [10, 5] {
                change(&mut terminal, columns, rows);
            }
            assert_eq!(
                looks_of_the_last_cell_and_the_next_character(&terminal),
                [on_the_screen[1]; 2],
                "{text:?} {rows}"
            );
        }
    }
}

#[test]
fn a_cell_left_empty_at_two_widths_has_the_look_of_the_later_one_when_a_row_of_its_line_comes_back()
{
    let text = "abcdefghi\x1B[4;31m한\r\x1B[24;34m글\x1B[mjklmnopqrst\r\n";
    let mut terminal = after((5, 1), text);
    change(&mut terminal, 10, 1);
    let look = look_at(&after((5, 1), "\x1B[34mx"), 1, 1);
    for rows in [1, 2] {
        change(&mut terminal, 10, rows);
        let read_back = Terminal::read_the_state(&terminal.write_the_state().unwrap()).unwrap();
        for terminal in [&terminal, &read_back] {
            assert_eq!(
                looks_of_the_last_cell_and_the_next_character(terminal),
                [look; 2],
                "{rows}"
            );
        }
    }
}

#[test]
fn a_cell_that_was_left_empty_keeps_its_look_when_its_row_in_the_history_ends_the_line() {
    let mut terminal = after((5, 1), "\x1B[4mabcd한\x1B[m\r\x1B[2K");
    change(&mut terminal, 5, 2);
    assert_eq!(rows_of(&terminal), ["abcd", ""]);
    assert_eq!(look_at(&terminal, 1, 5), look_at(&terminal, 1, 4));
}

#[test]
fn an_empty_cell_with_a_look_and_no_background_behind_the_text_is_not_of_the_line() {
    let gap_at_a_hard_end = |look: &str| format!("\x1B[{look}mabcd한\x1B[m\r\x1B[2K");
    for rows in [3, 1] {
        for (look, place) in [("4", (2, 1)), ("44", (3, 1)), ("4;44", (3, 1))] {
            let (terminal, _) = first_line_after((5, rows), &gap_at_a_hard_end(look), 4);
            assert_eq!(cursor_of(&terminal), place, "{rows} {look}");
        }
    }
}

#[test]
fn a_row_that_was_emptied_while_a_wrap_was_pending_keeps_its_cells_before_a_wide_character() {
    let (_, line) = first_line_after((5, 3), "abcde\x1B[T한", 10);
    assert_eq!(line, ".....한cde");
}

#[test]
fn a_row_with_a_background_alone_goes_first_when_the_columns_grow_and_the_rows_shrink() {
    let text = "1\r\n2\r\nabcde\x1B[44m\x1B[K\x1B[m\x1B[H";
    for (rows, shown) in [(3, ["1", "2", "abcde"]), (4, ["1", "2", "abcde"])] {
        let mut terminal = after((4, 4), text);
        change(&mut terminal, 6, rows);
        assert_eq!(rows_in(&terminal, 1, 3), shown, "{rows}");
        assert_eq!(terminal.count_of_rows_of_the_history(), 0, "{rows}");
    }
}

#[test]
fn the_main_screen_is_wrapped_again_under_a_full_screen_program() {
    let line = letters(120);
    let mut terminal = after((100, 24), &format!("{line}\x1B[?1049h"));
    change(&mut terminal, 50, 24);
    terminal.take(b"\x1B[?1049l");
    assert_eq!(rows_in(&terminal, 1, 3), divided(&line, 50));
    assert_eq!(row_of(&terminal, 4), "");
    assert_eq!(cursor_of(&terminal), (3, 21));
}

#[test]
fn the_main_screen_is_wrapped_again_before_the_older_sequences_switch_back() {
    let line = letters(120);
    for mode in ["1047", "47"] {
        let mut terminal = after((100, 24), &format!("{line}\x1B[?{mode}h"));
        change(&mut terminal, 50, 24);
        terminal.take(format!("\x1B[?{mode}l").as_bytes());
        assert_eq!(rows_in(&terminal, 1, 3), divided(&line, 50), "{mode}");
        assert_eq!(row_of(&terminal, 4), "", "{mode}");
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Letter,
    CharacterOfTwoCells,
    LineEnd,
    Size(u16, u16),
    EnterTheAlternateScreen,
    LeaveTheAlternateScreen,
}

fn steps_on_the_main_screen() -> Vec<Step> {
    let mut steps = vec![Step::Letter, Step::CharacterOfTwoCells, Step::LineEnd];
    for columns in 2..=4 {
        steps.extend((1..=3).map(|rows| Step::Size(columns, rows)));
    }
    steps
}

fn is_the_alternate_screen_in_use_after(order: &[Step]) -> bool {
    order
        .iter()
        .rfind(|step| {
            matches!(
                step,
                Step::EnterTheAlternateScreen | Step::LeaveTheAlternateScreen
            )
        })
        .is_some_and(|step| *step == Step::EnterTheAlternateScreen)
}

fn size_after(order: &[Step]) -> (u16, u16) {
    order
        .iter()
        .rev()
        .find_map(|step| match step {
            Step::Size(columns, rows) => Some((*columns, *rows)),
            Step::Letter
            | Step::CharacterOfTwoCells
            | Step::LineEnd
            | Step::EnterTheAlternateScreen
            | Step::LeaveTheAlternateScreen => None,
        })
        .unwrap_or(FIRST_SIZE)
}

fn changes_something(order: &[Step], step: Step) -> bool {
    match step {
        Step::Letter | Step::CharacterOfTwoCells | Step::LineEnd => true,
        Step::Size(columns, rows) => size_after(order) != (columns, rows),
        Step::EnterTheAlternateScreen => !is_the_alternate_screen_in_use_after(order),
        Step::LeaveTheAlternateScreen => is_the_alternate_screen_in_use_after(order),
    }
}

fn try_every_order(steps: &[Step], check: fn(&[Step])) {
    thread::scope(|scope| {
        for first in steps.iter().filter(|step| changes_something(&[], **step)) {
            scope.spawn(move || go_on_in_every_way(&mut vec![*first], steps, check));
        }
    });
}

fn go_on_in_every_way(order: &mut Vec<Step>, steps: &[Step], check: fn(&[Step])) {
    check(order);
    if order.len() == MOST_STEPS {
        return;
    }
    for step in steps {
        if changes_something(order, *step) {
            order.push(*step);
            go_on_in_every_way(order, steps, check);
            order.pop();
        }
    }
}

fn check_that_no_text_is_lost(order: &[Step]) {
    let mut terminal = terminal_of(FIRST_SIZE.0, FIRST_SIZE.1);
    let mut lines = vec![String::new()];
    for ((step, letter), syllable) in order.iter().zip('a'..).zip('가'..) {
        let mut written = String::new();
        match step {
            Step::Letter => written.push(letter),
            Step::CharacterOfTwoCells => written.push(syllable),
            Step::LineEnd => written.push_str("\r\n"),
            Step::Size(columns, rows) => change(&mut terminal, *columns, *rows),
            Step::EnterTheAlternateScreen => written.push_str("\x1B[?1049h"),
            Step::LeaveTheAlternateScreen => written.push_str("\x1B[?1049l"),
        }
        terminal.take(written.as_bytes());
        if terminal.screen_in_use() == ScreenInUse::Alternate {
            continue;
        }
        match step {
            Step::Letter | Step::CharacterOfTwoCells => {
                if let Some(line) = lines.last_mut() {
                    line.push_str(&written);
                }
            }
            Step::LineEnd => lines.push(String::new()),
            Step::Size(..) | Step::EnterTheAlternateScreen | Step::LeaveTheAlternateScreen => {}
        }
    }
    terminal.take(b"\x1B[?1049l");
    while lines.pop_if(|line| line.is_empty()).is_some() {}
    assert_eq!(every_line_of(&terminal), lines, "{order:?}");
}

fn check_an_order_with_the_alternate_screen(order: &[Step]) {
    if order.contains(&Step::EnterTheAlternateScreen) {
        check_that_no_text_is_lost(order);
    }
}

#[test]
fn no_order_of_text_and_changes_of_the_size_loses_text() {
    try_every_order(&steps_on_the_main_screen(), check_that_no_text_is_lost);
}

#[test]
fn no_order_with_the_alternate_screen_loses_text_of_the_main_screen() {
    let mut steps = steps_on_the_main_screen();
    steps.extend([Step::EnterTheAlternateScreen, Step::LeaveTheAlternateScreen]);
    try_every_order(&steps, check_an_order_with_the_alternate_screen);
}
