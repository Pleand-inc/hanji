#![cfg(test)]

use hanji_engine::terminal::{Color, Kind, Look, Row, Size, Terminal};

use crate::reading::{
    after, cursor_of, full_of_letters, numbered_rows, numbers, rows_in, rows_of, terminal_of, to,
};

const MOST_BYTES: usize = 4_194_304;
const SITE: &str = "https://example.com";

pub fn rows_that_left(terminal: &Terminal) -> Vec<Row> {
    terminal
        .rows_of_the_history(0, terminal.count_of_rows_of_the_history())
        .unwrap()
}

pub fn text_of(row: &Row) -> String {
    let mut text = String::new();
    for (column, cell) in (0..).zip(row.cells()) {
        match cell.kind() {
            Kind::Empty => text.push('.'),
            Kind::OneCell | Kind::FirstOfTwo => text.extend(row.points_at(column).as_slice()),
            Kind::SecondOfTwo => {}
        }
    }
    text.trim_end_matches('.').to_owned()
}

pub fn history_of(terminal: &Terminal) -> Vec<String> {
    rows_that_left(terminal).iter().map(text_of).collect()
}

pub fn lines_of(history: &[Row], screen: &[&Row]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut goes_on = false;
    for row in history.iter().chain(screen.iter().copied()) {
        if !goes_on {
            lines.push(String::new());
        }
        if let Some(line) = lines.last_mut() {
            line.push_str(&text_of(row));
        }
        goes_on = row.ends_softly();
    }
    lines
}

pub fn every_line_of(terminal: &Terminal) -> Vec<String> {
    let screen: Vec<&Row> = (0..terminal.size().rows)
        .filter_map(|row| terminal.row(row))
        .collect();
    let mut lines = lines_of(&rows_that_left(terminal), &screen);
    while lines.pop_if(|line| line.is_empty()).is_some() {}
    lines
}

pub fn numbered_lines(count: u16) -> String {
    numbers(1, count).join("\r\n")
}

pub fn change(terminal: &mut Terminal, columns: u16, rows: u16) {
    terminal.change_the_size(Size { columns, rows }).unwrap();
}

type Content = (Vec<String>, Vec<String>, (u16, u16));

pub fn content_of(terminal: &Terminal) -> Content {
    (history_of(terminal), rows_of(terminal), cursor_of(terminal))
}

pub type WrittenCell = (Kind, Vec<char>, Look, Option<String>);

pub fn cells_of(terminal: &Terminal, row: &Row) -> Vec<WrittenCell> {
    (0..)
        .zip(row.cells())
        .map(|(column, cell)| {
            let address = row
                .link_at(column)
                .and_then(|link| terminal.address_of_the_link(link));
            (
                cell.kind(),
                row.points_at(column).as_slice().to_vec(),
                terminal.look(cell.look()),
                address.map(str::to_owned),
            )
        })
        .collect()
}

fn color_of_a_number(number: u32) -> Color {
    let [_, red, green, blue] = number.to_be_bytes();
    Color::Direct { red, green, blue }
}

fn letter_in_the_color(number: u32) -> String {
    let [_, red, green, blue] = number.to_be_bytes();
    format!("\x1B[38;2;{red};{green};{blue}mx")
}

#[test]
fn lines_that_scroll_out_are_in_the_history_and_the_others_on_the_screen() {
    let terminal = after((80, 24), &numbered_lines(100));
    assert_eq!(history_of(&terminal), numbers(1, 76));
    assert_eq!(rows_of(&terminal), numbers(77, 100));
}

#[test]
fn a_row_leaves_with_its_color_its_link_and_its_soft_end() {
    let letters = "x".repeat(150);
    let text = format!("\x1B[31m\x1B]8;;{SITE}\x1B\\{letters}\x1B[2S");
    let terminal = after((100, 24), &text);
    let rows = rows_that_left(&terminal);
    let ends: Vec<bool> = rows.iter().map(Row::ends_softly).collect();
    assert_eq!(ends, [true, false]);
    let written: Vec<_> = rows
        .iter()
        .flat_map(|row| cells_of(&terminal, row))
        .take(150)
        .collect();
    assert_eq!(written.len(), 150);
    for (_, points, look, address) in written {
        assert_eq!(points, ['x']);
        assert_eq!(look.text, Color::OfThePalette(1));
        assert_eq!(address.as_deref(), Some(SITE));
    }
}

#[test]
fn a_cell_of_each_kind_is_the_same_in_the_history_as_on_the_screen() {
    let link = format!("\x1B]8;;{SITE}\x1B\\");
    let text = format!(
        "a\u{301}{link}한\x1B[31mb\x1B]8;;\x1B\\\x1B[1C\u{2764}\u{FE0F}\x1B[44m\x1B[2X\x1B[2Cc한한"
    );
    let mut terminal = after((13, 3), &text);
    let on_the_screen: Vec<_> = (0..2)
        .map(|row| cells_of(&terminal, terminal.row(row).unwrap()))
        .collect();
    terminal.take(b"\x1B[2S");
    let in_the_history: Vec<_> = rows_that_left(&terminal)
        .iter()
        .map(|row| cells_of(&terminal, row))
        .collect();
    assert_eq!(in_the_history, on_the_screen);
}

#[test]
fn lines_above_a_fixed_box_leave_once_and_in_order() {
    let text = format!(
        "{}\x1B[1;19r{}\r\n{}",
        numbered_rows(24),
        to(19, 1),
        numbers(101, 130).join("\r\n")
    );
    let terminal = after((80, 24), &text);
    let left: Vec<String> = [numbers(1, 19), numbers(101, 111)].concat();
    assert_eq!(history_of(&terminal), left);
    assert_eq!(rows_in(&terminal, 20, 24), numbers(20, 24));
}

#[test]
fn lines_of_a_region_below_row_1_do_not_leave() {
    let mut terminal = after((80, 24), &numbered_lines(30));
    let before = history_of(&terminal);
    terminal.take(format!("\x1B[2;24r{}{}", to(24, 1), "\r\nx".repeat(30)).as_bytes());
    assert_eq!(history_of(&terminal), before);
}

#[test]
fn each_way_to_move_the_screen_up_by_one_row_gives_the_first_row_to_the_history() {
    for sent in ["\n", "\x0B", "\x0C", "\x1BD", "\x1BE", "x"] {
        let terminal = after((10, 3), &format!("1\r\n2\r\nabcdefghij{sent}"));
        assert_eq!(history_of(&terminal), ["1"], "{sent:?}");
    }
}

#[test]
fn any_part_of_the_history_is_read_by_the_places_of_its_rows() {
    let terminal = after((4, 1), "1\r\nabcdefghij\r\n한한한\r\n4\r\n");
    let every_row = history_of(&terminal);
    assert_eq!(every_row, ["1", "abcd", "efgh", "ij", "한한", "한", "4"]);
    for first in 0..=every_row.len() {
        for count in 0..=every_row.len() {
            let read: Vec<String> = terminal
                .rows_of_the_history(first, count)
                .unwrap()
                .iter()
                .map(text_of)
                .collect();
            let expected: Vec<String> = every_row.iter().skip(first).take(count).cloned().collect();
            assert_eq!(read, expected, "{first}, {count}");
        }
    }
}

#[test]
fn rows_leave_and_come_back_when_nothing_was_written_in_between() {
    let mut terminal = after((80, 40), &numbered_lines(140));
    let before = content_of(&terminal);
    change(&mut terminal, 80, 28);
    assert_eq!(history_of(&terminal), numbers(1, 112));
    assert_eq!(rows_of(&terminal), numbers(113, 140));
    change(&mut terminal, 80, 40);
    assert_eq!(content_of(&terminal), before);
}

#[test]
fn a_part_of_a_line_comes_back_and_leaves_again_as_the_same_line() {
    let mut terminal = after((4, 2), "abcdefghijklmnop");
    change(&mut terminal, 4, 3);
    assert_eq!(history_of(&terminal), ["abcd"]);
    assert_eq!(rows_of(&terminal), ["efgh", "ijkl", "mnop"]);
    assert!(terminal.last_row_of_the_history_goes_on());
    change(&mut terminal, 4, 1);
    assert_eq!(terminal.count_of_lines_of_the_history(), 1);
    assert_eq!(history_of(&terminal), ["abcd", "efgh", "ijkl"]);
}

#[test]
fn empty_rows_below_the_text_go_and_come_without_the_history() {
    let mut terminal = after((80, 40), &numbered_rows(10));
    for rows in [28, 40] {
        change(&mut terminal, 80, rows);
        assert_eq!(rows_in(&terminal, 1, 10), numbers(1, 10), "{rows}");
        assert_eq!(terminal.count_of_rows_of_the_history(), 0, "{rows}");
    }
}

#[test]
fn empty_rows_follow_the_text_when_the_history_has_no_more() {
    let mut terminal = after((80, 28), &numbered_rows(28));
    change(&mut terminal, 80, 40);
    assert_eq!(rows_in(&terminal, 1, 28), numbers(1, 28));
    assert_eq!(rows_in(&terminal, 29, 40), vec![""; 12]);
}

#[test]
fn a_cursor_whose_row_went_to_the_history_goes_to_row_1_and_keeps_its_column() {
    let text = format!("{}{}", full_of_letters(80, 40), to(5, 7));
    let mut terminal = after((80, 40), &text);
    change(&mut terminal, 80, 28);
    assert_eq!(cursor_of(&terminal), (1, 7));
}

#[test]
fn empty_rows_go_before_rows_of_text() {
    let mut terminal = after((80, 40), &numbered_rows(35));
    change(&mut terminal, 80, 28);
    assert_eq!(history_of(&terminal), numbers(1, 7));
    assert_eq!(rows_of(&terminal), numbers(8, 35));
}

#[test]
fn rows_come_back_when_the_last_row_holds_the_cursor_alone() {
    let text = format!(
        "{}\x1B[2J{}{}",
        numbered_lines(128),
        numbered_rows(10),
        to(28, 1)
    );
    let mut terminal = after((80, 28), &text);
    change(&mut terminal, 80, 40);
    assert_eq!(rows_in(&terminal, 1, 12), numbers(89, 100));
    assert_eq!(cursor_of(&terminal), (40, 1));
}

#[test]
fn rows_come_back_when_the_last_row_holds_text_and_not_the_cursor() {
    let mut terminal = after((80, 28), &format!("{}{}", numbered_lines(128), to(5, 1)));
    change(&mut terminal, 80, 40);
    assert_eq!(rows_of(&terminal), numbers(89, 128));
    assert_eq!(cursor_of(&terminal), (17, 1));
}

#[test]
fn rows_that_the_alternate_screen_drops_do_not_go_to_the_history() {
    let text = format!("{}\x1B[?1049h{}", numbered_lines(60), numbered_rows(40));
    let mut terminal = after((80, 40), &text);
    let before = history_of(&terminal);
    change(&mut terminal, 80, 28);
    change(&mut terminal, 80, 40);
    assert_eq!(history_of(&terminal), before);
}

#[test]
fn the_main_screen_leaves_and_comes_back_under_a_full_screen_program() {
    let mut terminal = after((80, 40), &numbered_lines(140));
    let before = content_of(&terminal);
    terminal.take(b"\x1B[?1049h");
    change(&mut terminal, 80, 28);
    change(&mut terminal, 80, 40);
    terminal.take(b"\x1B[?1049l");
    assert_eq!(content_of(&terminal), before);
}

#[test]
fn the_history_is_cleared_on_the_main_screen_and_the_screen_stays() {
    let mut terminal = after((80, 24), &numbered_lines(124));
    terminal.take(b"\x1B[3J");
    assert_eq!(terminal.count_of_rows_of_the_history(), 0);
    assert_eq!(rows_of(&terminal), numbers(101, 124));
}

#[test]
fn a_full_screen_program_does_not_clear_the_history() {
    let mut terminal = after((80, 24), &numbered_lines(124));
    let before = content_of(&terminal);
    terminal.take(b"\x1B[?1049h\x1B[3J\x1B[?1049l");
    assert_eq!(content_of(&terminal), before);
}

#[test]
fn the_history_holds_the_last_10_000_lines() {
    let mut terminal = terminal_of(80, 24);
    for number in 1..=50_000 {
        terminal.take(format!("{number:020}\r\n").as_bytes());
    }
    let expected: Vec<String> = (39_978..=49_977)
        .map(|number| format!("{number:020}"))
        .collect();
    assert_eq!(terminal.count_of_lines_of_the_history(), 10_000);
    assert_eq!(history_of(&terminal), expected);
}

#[test]
fn the_history_holds_the_last_lines_that_fit_into_its_bytes() {
    let mut terminal = terminal_of(100, 24);
    for number in 1..=50_000 {
        terminal.take(format!("{number:01000}\r\n").as_bytes());
        assert!(terminal.bytes_of_the_history() <= MOST_BYTES, "{number}");
    }
    let lines: Vec<usize> = every_line_of(&terminal)
        .iter()
        .map(|line| {
            assert_eq!(line.len(), 1_000);
            line.parse().unwrap()
        })
        .collect();
    let first = lines[0];
    assert_eq!(lines, (first..=50_000).collect::<Vec<_>>());
    assert!(terminal.count_of_lines_of_the_history() >= 4_000);
}

fn rows_of_the_history_above(content_of_the_box: &str) -> Vec<usize> {
    let mut terminal = after((100, 24), &format!("{content_of_the_box}\x1B[m\x1B[1;10r"));
    for number in 1..=50_000 {
        terminal.take(format!("{number:01000}\r\n").as_bytes());
    }
    history_of(&terminal)
        .iter()
        .map(|row| row.parse().unwrap())
        .collect()
}

#[test]
fn looks_and_links_of_the_screen_take_no_room_from_the_history() {
    let long_path = "a".repeat(681);
    let letters = (1..=1_400)
        .map(|number| {
            let letter = letter_in_the_color(number);
            format!("\x1B]8;;{SITE}{long_path}\x1B\\{letter}")
        })
        .collect::<Vec<_>>()
        .concat();
    let box_of_letters = format!("{}{letters}\x1B]8;;\x1B\\", to(11, 1));
    assert_eq!(
        rows_of_the_history_above(&box_of_letters),
        rows_of_the_history_above("")
    );
}

#[test]
fn looks_and_links_count_into_the_bytes_of_the_history() {
    let two_letters = format!("\x1B[31m\x1B]8;id=1;{SITE}\x1B\\a\x1B[32m\x1B]8;id=2;{SITE}\x1B\\b");
    let line = format!("{}\r\n", two_letters.repeat(40));
    let mut terminal = terminal_of(80, 2);
    for number in 1..=50_000 {
        terminal.take(line.as_bytes());
        assert!(terminal.bytes_of_the_history() <= MOST_BYTES, "{number}");
    }
    assert!(terminal.count_of_lines_of_the_history() < 10_000);
    let last = terminal.count_of_rows_of_the_history() - 1;
    let rows = terminal.rows_of_the_history(last, 1).unwrap();
    let colors: Vec<Color> = cells_of(&terminal, &rows[0])
        .iter()
        .map(|(_, _, look, _)| look.text)
        .collect();
    assert_eq!(
        colors,
        [Color::OfThePalette(1), Color::OfThePalette(2)].repeat(40)
    );
}

#[test]
fn a_look_that_only_the_history_uses_is_not_given_to_other_text() {
    let mut terminal = after((10, 1), "\x1B[31mred\r\n");
    for number in 1..=70_000 {
        terminal.take(format!("\r{}", letter_in_the_color(number)).as_bytes());
    }
    let rows = rows_that_left(&terminal);
    let (_, _, look, _) = &cells_of(&terminal, &rows[0])[0];
    assert_eq!(look.text, Color::OfThePalette(1));
}

#[test]
fn the_oldest_lines_go_when_the_history_holds_every_look() {
    let mut terminal = terminal_of(100, 1);
    for number in 1..=70_000 {
        terminal.take(letter_in_the_color(number).as_bytes());
        if number % 100 == 0 {
            terminal.take(b"\r\n");
        }
    }
    let rows = rows_that_left(&terminal);
    assert!((600..700).contains(&rows.len()), "{}", rows.len());
    let cells: Vec<_> = rows
        .iter()
        .flat_map(|row| cells_of(&terminal, row))
        .collect();
    let first = 70_001 - u32::try_from(cells.len()).unwrap();
    for (number, (_, _, look, _)) in (first..).zip(cells) {
        assert_eq!(look.text, color_of_a_number(number), "{number}");
    }
}

#[test]
fn a_line_takes_no_further_row_from_16_384_cells_on() {
    let text = format!("{}{}", "x".repeat(20_000), "\r\n".repeat(24));
    let terminal = after((100, 24), &text);
    let lengths: Vec<usize> = lines_of(&rows_that_left(&terminal), &[])
        .iter()
        .map(String::len)
        .collect();
    assert_eq!(lengths, [16_400, 3_600]);
    assert_eq!(terminal.count_of_lines_of_the_history(), 2);
}

#[test]
fn each_part_of_a_long_line_counts_as_a_line() {
    let lines: Vec<String> = ('a'..='z').cycle().take(9_999).map(String::from).collect();
    let text = format!("{}\r\n\r\n\x1B[H", lines.join("\r\n"));
    let mut terminal = after((100, 2), &text);
    assert_eq!(history_of(&terminal), lines);
    terminal.take(format!("{}\r\n\r\n", "x".repeat(20_000)).as_bytes());
    assert_eq!(terminal.count_of_lines_of_the_history(), 10_000);
    assert_eq!(history_of(&terminal)[..9_998], lines[1..]);
}

#[test]
fn a_gigabyte_of_letters_without_a_line_feed_leaves_its_last_ones_in_order() {
    let letters: String = ('a'..='z').cycle().take(1_000_000).collect();
    let mut terminal = terminal_of(100, 24);
    for _ in 0..1_000 {
        terminal.take(letters.as_bytes());
        assert!(terminal.bytes_of_the_history() <= MOST_BYTES);
        assert!(terminal.count_of_lines_of_the_history() <= 10_000);
    }
    let kept = lines_of(&rows_that_left(&terminal), &[]).concat();
    assert!(kept.len() > 3_000_000);
    let letters_that_left = 1_000 * letters.len() - 24 * 100;
    let letters_that_are_gone = letters_that_left - kept.len();
    let expected = letters
        .chars()
        .cycle()
        .skip(letters_that_are_gone % letters.len());
    let first_that_is_wrong = kept
        .chars()
        .zip(expected)
        .position(|(kept, expected)| kept != expected);
    assert_eq!(first_that_is_wrong, None);
}
