#![cfg(test)]

use hanji_engine::terminal::{Attribute, LinkNumber, Place, Size, Terminal};

use crate::history::{cells_of, rows_that_left};
use crate::reading::{after, look_at, row_of, to};

const SITE: &str = "https://example.com";

fn link(parameters: &str, address: &str) -> String {
    format!("\x1B]8;{parameters};{address}\x1B\\")
}

fn linked(parameters: &str, address: &str, text: &str) -> String {
    format!("{}{text}{}", link(parameters, address), link("", ""))
}

fn link_at(terminal: &Terminal, row: u16, column: u16) -> Option<LinkNumber> {
    terminal.link_at(Place {
        row: row - 1,
        column: column - 1,
    })
}

fn address_at(terminal: &Terminal, row: u16, column: u16) -> Option<&str> {
    terminal.address_of_the_link(link_at(terminal, row, column)?)
}

fn linked_columns(terminal: &Terminal, row: u16) -> Vec<u16> {
    (1..=terminal.size().columns)
        .filter(|column| link_at(terminal, row, *column).is_some())
        .collect()
}

fn cells_with_a_link_each(count: usize, link_of: impl Fn(usize) -> String) -> Terminal {
    let text: String = (0..count).map(link_of).collect();
    after((100, 100), &text)
}

fn cells_with_a_link(terminal: &Terminal, count: u16) -> Vec<bool> {
    (0..count)
        .map(|cell| link_at(terminal, cell / 100 + 1, cell % 100 + 1).is_some())
        .collect()
}

fn the_last_of(count: usize, linked: usize) -> Vec<bool> {
    (0..count).map(|cell| cell >= count - linked).collect()
}

#[test]
fn two_parts_with_one_id_and_one_address_are_one_link() {
    let text = format!(
        "{}\r\n{}",
        linked("id=1", SITE, "ab"),
        linked("id=1", SITE, "cd")
    );
    let terminal = after((10, 3), &text);
    let first = link_at(&terminal, 1, 1);
    assert_eq!(address_at(&terminal, 1, 1), Some(SITE));
    for (row, column) in [(1, 2), (2, 1), (2, 2)] {
        assert_eq!(link_at(&terminal, row, column), first);
    }
}

#[test]
fn one_id_with_another_address_or_one_address_with_another_id_is_another_link() {
    let text = [
        linked("id=1", SITE, "a"),
        linked("id=1", "https://example.org", "b"),
        linked("id=2", SITE, "c"),
    ]
    .concat();
    let terminal = after((10, 3), &text);
    let [first, second, third] = [1, 2, 3].map(|column| link_at(&terminal, 1, column).unwrap());
    assert!(first != second && first != third && second != third);
}

#[test]
fn an_id_is_found_among_other_parameters() {
    let text = [linked("a=b:id=1", SITE, "a"), linked("id=1:c=d", SITE, "b")].concat();
    let terminal = after((10, 3), &text);
    assert!(link_at(&terminal, 1, 1).is_some());
    assert_eq!(link_at(&terminal, 1, 1), link_at(&terminal, 1, 2));
}

#[test]
fn one_address_twice_without_an_id_is_two_links() {
    let text = format!("{}\r\n{}", linked("", SITE, "ab"), linked("", SITE, "cd"));
    let terminal = after((10, 3), &text);
    assert_eq!(address_at(&terminal, 1, 1), Some(SITE));
    assert_eq!(address_at(&terminal, 2, 1), Some(SITE));
    assert_eq!(link_at(&terminal, 1, 1), link_at(&terminal, 1, 2));
    assert_ne!(link_at(&terminal, 1, 1), link_at(&terminal, 2, 1));
}

#[test]
fn a_link_with_an_address_or_an_id_past_its_limit_is_not_begun() {
    let longest_address = "a".repeat(2_083);
    let longest_id = format!("id={}", "i".repeat(250));
    let whole = after((10, 3), &linked(&longest_id, &longest_address, "ab"));
    assert_eq!(address_at(&whole, 1, 2), Some(longest_address.as_str()));
    for begun in [
        linked("", &format!("{longest_address}a"), "ab"),
        linked(&format!("{longest_id}i"), SITE, "ab"),
        format!(
            "{}{}ab",
            link("", SITE),
            link("", &format!("{longest_address}a"))
        ),
    ] {
        let terminal = after((10, 3), &begun);
        assert_eq!(row_of(&terminal, 1), "ab");
        assert_eq!(linked_columns(&terminal, 1), [0; 0]);
    }
}

#[test]
fn an_address_that_is_not_text_begins_no_link() {
    let mut terminal = after((10, 3), "");
    terminal.take(b"\x1B]8;;https://\xFF\x1B\\ab");
    assert_eq!(row_of(&terminal, 1), "ab");
    assert_eq!(linked_columns(&terminal, 1), [0; 0]);
}

#[test]
fn a_control_character_from_u0080_to_u009f_in_an_address_or_an_id_begins_no_link() {
    for (sign, linked_with_it) in [
        ('\u{80}', vec![]),
        ('\u{85}', vec![]),
        ('\u{9F}', vec![]),
        ('\u{A0}', vec![1, 2]),
    ] {
        for begun in [
            link("", &format!("https://a{sign}b")),
            link(&format!("id=1{sign}"), "https://a"),
        ] {
            let terminal = after((10, 3), &format!("{begun}ab"));
            assert_eq!(row_of(&terminal, 1), "ab", "{begun:?}");
            assert_eq!(linked_columns(&terminal, 1), linked_with_it, "{begun:?}");
        }
    }
}

#[test]
fn a_control_byte_is_left_out_of_an_address_and_of_an_id() {
    let with_control_bytes = linked("id=1\x012", "https://a\n\x7Fb", "x");
    let without = linked("id=12", "https://ab", "y");
    let terminal = after((10, 3), &format!("{with_control_bytes}{without}"));
    assert_eq!(row_of(&terminal, 1), "xy");
    assert_eq!(address_at(&terminal, 1, 1), Some("https://ab"));
    assert_eq!(link_at(&terminal, 1, 1), link_at(&terminal, 1, 2));
}

#[test]
fn a_change_of_the_look_does_not_end_a_link() {
    let text = format!("{}a\x1B[1mb\x1B[mc{}d", link("", SITE), link("", ""));
    let terminal = after((10, 3), &text);
    assert_eq!(linked_columns(&terminal, 1), [1, 2, 3]);
    assert!(look_at(&terminal, 1, 2).has(Attribute::Bold));
}

#[test]
fn both_cells_of_a_wide_character_have_the_link() {
    let terminal = after((10, 3), &format!("a{}b", linked("", SITE, "한")));
    assert_eq!(linked_columns(&terminal, 1), [2, 3]);
}

#[test]
fn a_repeated_character_has_the_link_that_is_open() {
    let terminal = after((10, 3), &format!("a{}\x1B[2b", link("", SITE)));
    assert_eq!(linked_columns(&terminal, 1), [2, 3]);
}

#[test]
fn a_link_goes_with_what_is_written_over_or_erased() {
    let abcdef = linked("", SITE, "abcdef");
    for (change, left) in [
        ("\x1B[1;3Hx", vec![1, 2, 4, 5, 6]),
        ("\x1B[1;3H\x1B[2X", vec![1, 2, 5, 6]),
        ("\x1B[1;3H\x1B[K", vec![1, 2]),
        ("\x1B[2J", vec![]),
        ("\x1B[1;3H\x1B[2@", vec![1, 2, 5, 6, 7, 8]),
        ("\x1B[1;3H\x1B[2P", vec![1, 2, 3, 4]),
    ] {
        let terminal = after((10, 3), &format!("{abcdef}{change}"));
        assert_eq!(linked_columns(&terminal, 1), left, "{change:?}");
    }
}

#[test]
fn a_link_stays_on_its_character_when_the_size_changes() {
    let mut terminal = after((10, 3), &format!("ab{}", linked("", SITE, "cd")));
    terminal
        .change_the_size(Size {
            columns: 12,
            rows: 3,
        })
        .unwrap();
    assert_eq!(linked_columns(&terminal, 1), [3, 4]);
}

#[test]
fn a_switch_of_the_screen_a_soft_reset_and_the_end_of_a_command_do_not_end_a_link() {
    let command = "\x1B]133;C\x1B\\\x1B]133;D\x1B\\";
    for change in ["\x1B[?47h", "\x1B[!p", command] {
        let terminal = after((10, 3), &format!("{}{change}a", link("", SITE)));
        assert_eq!(linked_columns(&terminal, 1), [1], "{change:?}");
    }
}

fn rows_with_a_link_each(count: usize, link_of: impl Fn(usize) -> String) -> Terminal {
    let rows: Vec<String> = (1..=count).map(link_of).collect();
    after((100, 24), &rows.join("\r\n"))
}

fn first_cells_of(terminal: &Terminal) -> Vec<(String, Option<String>)> {
    let on_the_screen = (0..terminal.size().rows).filter_map(|row| terminal.row(row));
    rows_that_left(terminal)
        .iter()
        .chain(on_the_screen)
        .map(|row| {
            let (_, points, _, address) = cells_of(terminal, row).swap_remove(0);
            (points.into_iter().collect(), address)
        })
        .collect()
}

fn letters_with_the_address_on_the_last(
    count: usize,
    linked: usize,
    address: &str,
) -> Vec<(String, Option<String>)> {
    the_last_of(count, linked)
        .into_iter()
        .map(|is_linked| ("x".to_owned(), is_linked.then(|| address.to_owned())))
        .collect()
}

#[test]
fn the_links_of_the_last_4096_rows_keep_their_address_and_the_text_of_the_others_stays() {
    let terminal = rows_with_a_link_each(10_000, |_| linked("", SITE, "x"));
    assert_eq!(
        first_cells_of(&terminal),
        letters_with_the_address_on_the_last(10_000, 4_096, SITE)
    );
}

#[test]
fn the_last_4096_links_with_an_id_keep_their_address() {
    let terminal =
        cells_with_a_link_each(5_000, |number| linked(&format!("id={number}"), SITE, "x"));
    assert_eq!(
        cells_with_a_link(&terminal, 5_000),
        the_last_of(5_000, 4_096)
    );
}

#[test]
fn an_id_that_lost_its_address_begins_another_link() {
    let first = linked("id=1", SITE, "a");
    let others = linked("", SITE, "x").repeat(4_096);
    let terminal = after((100, 100), &format!("{first}{others}{}{first}", to(100, 1)));
    assert_eq!(address_at(&terminal, 1, 1), None);
    assert_eq!(address_at(&terminal, 100, 1), Some(SITE));
}

#[test]
fn a_link_that_is_used_again_keeps_the_age_of_its_beginning() {
    let terminal = cells_with_a_link_each(4_098, |number| match number {
        0 => linked("id=1", SITE, "a"),
        4_096 => linked("id=1", SITE, "b"),
        _ => linked("", SITE, "x"),
    });
    let with_a_link: Vec<bool> = (0..4_098).map(|cell| cell != 0 && cell != 4_096).collect();
    assert_eq!(cells_with_a_link(&terminal, 4_098), with_a_link);
}

#[test]
fn addresses_of_2083_bytes_leave_room_for_503_links() {
    let address = "a".repeat(2_083);
    let terminal = rows_with_a_link_each(1_000, |_| linked("", &address, "x"));
    assert_eq!(
        first_cells_of(&terminal),
        letters_with_the_address_on_the_last(1_000, 503, &address)
    );
}

#[test]
fn an_id_counts_in_the_bytes_of_a_link() {
    let address = "a".repeat(1_000);
    let terminal = rows_with_a_link_each(1_000, |number| {
        linked(&format!("id={number:0250}"), &address, "x")
    });
    assert_eq!(
        first_cells_of(&terminal),
        letters_with_the_address_on_the_last(1_000, 838, &address)
    );
}

#[test]
fn a_mark_that_joins_a_character_leaves_its_link_as_it_is() {
    let without = after((10, 3), &format!("e{}\u{301}", link("", SITE)));
    assert_eq!(linked_columns(&without, 1), [0; 0]);
    let with = after((10, 3), &format!("{}\u{301}", linked("", SITE, "e")));
    assert_eq!(linked_columns(&with, 1), [1]);
}

#[test]
fn a_character_that_grows_takes_its_link_with_it() {
    let heart = linked("", SITE, "\u{2764}");
    let in_place = after((10, 3), &format!("{heart}\u{FE0F}"));
    assert_eq!(linked_columns(&in_place, 1), [1, 2]);
    let at_the_edge = after((10, 3), &format!("\x1B[1;10H{heart}\u{FE0F}"));
    assert_eq!(linked_columns(&at_the_edge, 1), [0; 0]);
    assert_eq!(linked_columns(&at_the_edge, 2), [1, 2]);
}
