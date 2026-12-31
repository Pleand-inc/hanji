#![cfg(test)]

use std::time::Duration;

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::{Modifier, Modifiers, Mouse, MousePhase, Told};
use hanji_protocol::row::{Cell, Row, Style};
use hanji_protocol::viewer::{FromViewer, ReadHistory};

use crate::pressed_keys::command;
use crate::world::{COLUMNS, ROWS, World, cell, row_of, tabs, wrapped};

const COMMAND: &[Modifier] = &[Modifier::Command];
const ROWS_BEFORE_THE_LINE: usize = 100;
const ROWS_THAT_DID_NOT_COME: &str =
    "글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요";
const ADDRESS_THAT_DID_NOT_COME: &str =
    "주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요";

fn world_with(line: Vec<Row>, rows_above_the_screen: usize) -> World {
    let mut world = World::of(tabs(1));
    let mut rows = vec![row_of("before"); ROWS_BEFORE_THE_LINE];
    rows.extend(line);
    rows.extend(vec![row_of("after"); usize::from(ROWS)]);
    let first = ROWS_BEFORE_THE_LINE + rows_above_the_screen;
    let screen = rows.split_off(first);
    world.holder.history = rows;
    world.first_row = u64::try_from(first).unwrap();
    world.show_rows(10, screen.into_iter().take(usize::from(ROWS)).collect());
    world.forget();
    world
}

fn full_row(letter: &str) -> String {
    letter.repeat(usize::from(COLUMNS))
}

fn line_of(beginning: &str, (full_rows, end): (usize, &str)) -> (String, Vec<Row>) {
    let left = usize::from(COLUMNS) - beginning.len();
    let first = format!("{beginning}{}", "a".repeat(left));
    let mut rows = vec![wrapped(&first)];
    rows.extend(vec![wrapped(&full_row("b")); full_rows]);
    rows.push(row_of(end));
    (
        format!("{first}{}{end}", full_row("b").repeat(full_rows)),
        rows,
    )
}

fn opened(world: &World) -> Vec<&str> {
    let addresses = world.orders.iter().filter_map(|order| {
        if let Order::Open { address, .. } = order {
            Some(address.as_str())
        } else {
            None
        }
    });
    addresses.collect()
}

#[test]
fn a_double_click_selects_a_word_that_begins_above_the_kept_rows() {
    let (line, rows) = line_of("see ~/work/", (70, "end then"));
    let mut world = world_with(rows, 71);
    world.click(2, (cell(1, 0), &[]));
    let path = line.strip_prefix("see ").unwrap().strip_suffix(" then");
    assert_eq!(world.copied(), [path.unwrap()]);
    assert!(world.session.count_of_kept_rows() <= 3 * usize::from(ROWS));
}

#[test]
fn a_triple_click_selects_a_line_that_begins_above_the_kept_rows() {
    let (line, rows) = line_of("a (b) c", (70, "the end"));
    let mut world = world_with(rows, 70);
    world.click(3, (cell(1, 0), &[]));
    assert_eq!(world.copied(), [line]);
}

#[test]
fn a_line_that_ends_below_the_kept_rows_is_selected_whole() {
    let (line, rows) = line_of("a", (3 * usize::from(ROWS), "end"));
    let count_of_rows = rows.len();
    let mut world = world_with(rows, count_of_rows);
    world.turn_the_wheel(100.0, (cell(1, 1), &[]));
    world.forget();
    world.click(3, (cell(1, 20), &[]));
    assert_eq!(world.copied(), [line]);
}

#[test]
fn a_press_that_ends_before_the_rows_came_selects_the_whole_line() {
    let (line, rows) = line_of("a", (3, "end"));
    let mut world = world_with(rows, 4);
    let press = world.mouse((MousePhase::Press, 3), cell(1, 0));
    let release = world.mouse((MousePhase::Release, 3), cell(1, 0));
    world.tell_at_once(vec![Told::Mouse(press), Told::Mouse(release)]);
    assert_eq!(world.copied(), [line]);
}

#[test]
fn a_drag_by_words_reaches_the_beginning_of_a_word_above_the_kept_rows() {
    let (line, rows) = line_of("", (3, "end then"));
    let mut world = world_with(rows, 4);
    world.press_at(2, (cell(5, 0), &[]));
    world.drag_to((cell(1, 0), &[]));
    world.let_go_at(2, (cell(1, 0), &[]));
    assert_eq!(world.copied(), [line]);
}

#[test]
fn an_address_that_begins_above_the_kept_rows_is_shown_and_opened_whole() {
    let (line, rows) = line_of("see https://example.com/", (3, "end"));
    let address = line.strip_prefix("see ").unwrap();
    let mut world = world_with(rows.clone(), 4);
    world.move_to((cell(1, 0), COMMAND));
    assert_eq!(world.address_under_the_pointer(), Some(address));

    let mut world = world_with(rows, 4);
    world.click(1, (cell(1, 0), COMMAND));
    assert_eq!(opened(&world), [address]);
}

#[test]
fn an_address_is_looked_for_no_further_than_the_longest_address_goes() {
    let (_, rows) = line_of("https://example.com/", (1_000, "end"));
    let mut world = world_with(rows, 1_001);
    world.move_to((cell(1, 0), COMMAND));
    assert_eq!(world.notice(), None);
    assert!(world.session.count_of_kept_rows() <= 5 * usize::from(ROWS));
}

fn reads(world: &World) -> Vec<ReadHistory> {
    let heard = world.holder.heard.iter().filter_map(|message| {
        if let FromViewer::ReadHistory(read) = message {
            Some(*read)
        } else {
            None
        }
    });
    heard.collect()
}

fn nothing_was_selected_copied_or_opened(world: &World) {
    assert_eq!(world.session.app.scene.terminals[0].selection, None);
    assert_eq!(world.copied(), [""; 0]);
    assert_eq!(opened(world), [""; 0]);
}

fn click_without_an_answer(rows: Vec<Row>, (clicks, held): (u8, &[Modifier])) -> World {
    let mut world = world_with(rows, 4);
    world.holder.answers_a_read = false;
    let modifiers = Modifiers::of(held);
    let press = world.mouse((MousePhase::Press, clicks), cell(1, 0));
    let release = world.mouse((MousePhase::Release, clicks), cell(1, 0));
    let with_the_modifiers =
        [press, release].map(|mouse| Told::Mouse(Mouse { modifiers, ..mouse }));
    world.tell_at_once(with_the_modifiers.to_vec());
    world
}

#[test]
fn what_begins_above_the_kept_rows_is_given_up_5_seconds_after_the_app_asked_or_with_the_holder() {
    let (_, rows) = line_of("https://example.com/", (3, "end"));
    for (clicks, held, sentence) in [
        (2, [].as_slice(), ROWS_THAT_DID_NOT_COME),
        (3, [].as_slice(), ROWS_THAT_DID_NOT_COME),
        (1, COMMAND, ADDRESS_THAT_DID_NOT_COME),
    ] {
        let mut world = click_without_an_answer(rows.clone(), (clicks, held));
        world.wait(4_999);
        assert_ne!(world.notice(), Some(sentence));
        assert_eq!(
            world.session.longest_wait(world.now),
            Some(Duration::from_millis(1))
        );
        world.wait(1);
        assert_eq!(world.notice(), Some(sentence));
        nothing_was_selected_copied_or_opened(&world);
        for read in reads(&world) {
            world.holder.answer_a_read(&read);
        }
        world.settle();
        nothing_was_selected_copied_or_opened(&world);

        let mut world = click_without_an_answer(rows.clone(), (clicks, held));
        world.end_the_holder();
        assert_eq!(world.notice(), Some(sentence));
        nothing_was_selected_copied_or_opened(&world);
    }
}

#[test]
fn a_later_selection_or_copy_takes_the_place_of_one_that_waits_for_its_rows() {
    let (_, rows) = line_of("", (3, "end then"));
    for selects_again in [true, false] {
        let mut world = world_with(rows.clone(), 4);
        world.show_rows(10, vec![row_of("end then"), row_of("ls -a")]);
        if !selects_again {
            world.click(2, (cell(1, 1), &[]));
        }
        world.holder.answers_a_read = false;
        world.forget();
        world.click(2, (cell(1, 0), &[]));
        let waits_for = reads(&world);
        assert_eq!(waits_for.len(), 1);
        world.wait(1_000);
        if selects_again {
            world.click(2, (cell(1, 1), &[]));
        }
        world.press_and_let_go(command("c"));
        world.wait(2_000);
        world.holder.answer_a_read(&waits_for[0]);
        world.settle();
        assert_eq!(world.copied().last(), Some(&"ls"));
        let selected = world.session.app.scene.terminals[0].selection.unwrap();
        assert_eq!((selected.start.row, selected.end.column), (1, 2));
    }
}

#[test]
fn a_click_elsewhere_ends_the_wait_for_the_rows_of_a_word_and_of_an_address() {
    let (_, rows) = line_of("https://example.com/", (3, "end"));
    for (clicks, held) in [(2, [].as_slice()), (1, COMMAND)] {
        let mut world = click_without_an_answer(rows.clone(), (clicks, held));
        let waits_for = reads(&world);
        assert_ne!(waits_for, []);
        world.wait(1_000);
        world.click(1, (cell(1, 5), &[]));
        world.wait(2_000);
        for read in waits_for {
            world.holder.answer_a_read(&read);
        }
        world.settle();
        nothing_was_selected_copied_or_opened(&world);
    }
}

#[test]
fn the_rows_that_the_holder_does_not_have_are_asked_for_once() {
    let mut world = world_with(vec![row_of("word")], 0);
    world.holder.history.clear();
    world.click(2, (cell(1, 0), &[]));
    assert_eq!(world.copied(), [""; 0]);
    assert_eq!(world.notice(), Some(ROWS_THAT_DID_NOT_COME));
}

#[test]
fn a_word_goes_on_over_the_cell_that_a_wide_letter_left_empty_at_the_end_of_a_row() {
    let mut first = wrapped(&"a".repeat(usize::from(COLUMNS) - 1));
    first.add(Cell::Empty, Style::default());
    let mut world = world_with(vec![first, row_of("한글 then")], 0);
    world.click(2, (cell(1, 1), &[]));
    let whole = format!("{}한글", "a".repeat(usize::from(COLUMNS) - 1));
    assert_eq!(world.copied(), [whole]);
}
