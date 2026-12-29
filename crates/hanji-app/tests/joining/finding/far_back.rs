#![cfg(test)]

use hanji_configuration::pipe::told::Told;
use hanji_protocol::row::Row;
use hanji_protocol::viewer::FromViewer;

use super::searched::{
    ROWS_OF_THE_HISTORY, THREE_ERRORS, count, current, enter, enter_with_shift, find, letters,
    marks, row_of_the_current_match, with_the_output, word, write_the_output,
};
use crate::pressed_keys::{BACKSPACE, ESCAPE, command, named};
use crate::world::{COLUMNS, ROWS, World, cell, modes, row_of, tab, tabs, with_a_drawer};

const LONG_HISTORY: u64 = 10_000;
const MOST_ROWS_OF_A_REQUEST: u32 = 1_000;
const MOST_ROWS_OF_THE_SEARCH: usize = 2_000;
const MOST_TURNS: usize = 2_000;
const MILLISECONDS_UNTIL_THE_APP_GIVES_UP: u64 = 5_000;
const NOT_FOUND: &str = "글을 모두 불러오지 못해서 찾지 못했어요. 다시 시도해 주세요";

fn count_of(world: &mut World, sought: &str) -> String {
    find(world, sought);
    count(world)
}

#[test]
fn the_oldest_kept_row_is_found_and_brought_into_view() {
    let mut world = with_the_output(&[(0, "begin")], LONG_HISTORY);

    assert_eq!(count_of(&mut world, "begin"), "1/1");

    assert_eq!(world.rows_shown(0)[0], "begin");
}

#[test]
fn the_newest_row_is_found_from_the_oldest_rows() {
    let last = LONG_HISTORY + u64::from(ROWS) - 1;
    let mut world = with_the_output(&[(last, "end")], LONG_HISTORY);
    world.turn_the_wheel(20_000.0, (cell(1, 1), &[]));
    assert_eq!(world.rows_shown(0)[0], "0");

    assert_eq!(count_of(&mut world, "end"), "1/1");

    assert_eq!(world.rows_shown(0).last().unwrap(), "end");
}

#[test]
fn the_alternate_screen_is_searched_alone() {
    let mut world = with_the_output(&THREE_ERRORS[..2], ROWS_OF_THE_HISTORY);
    world.use_the_alternate_screen(10, (modes(&[]), &["", "", "", "error"]));

    assert_eq!(count_of(&mut world, "error"), "1/1");

    assert_eq!(current(&world), Some(letters(3, 0..5)));
}

#[test]
fn the_other_terminal_of_the_tab_and_another_tab_are_not_searched() {
    let mut world = World::of(vec![with_a_drawer(tab(1)), tab(2)]);
    world.show(10, &["ready"]);
    world.show(11, &["error"]);
    world.show(20, &["error"]);

    assert_eq!(count_of(&mut world, "error"), "없음");
}

fn with_the_letter_e(times: usize) -> World {
    let columns = usize::from(COLUMNS);
    let full_rows = vec!["e".repeat(columns); times / columns];
    let texts = full_rows.into_iter().chain(["e".repeat(times % columns)]);
    let mut rows: Vec<Row> = texts.map(|text| row_of(&text)).collect();
    let on_the_screen = rows.split_off(rows.len() - usize::from(ROWS));
    let mut world = World::of(tabs(1));
    world.first_row = u64::try_from(rows.len()).unwrap();
    world.holder.history = rows;
    world.show_rows(10, on_the_screen);
    world
}

#[test]
fn the_steps_go_round_among_the_10_000_matches_that_are_counted() {
    let mut world = with_the_letter_e(50_000);
    let of_the_last = Some(letters(27, 19..20));

    assert_eq!(count_of(&mut world, "e"), "1/10000+");
    assert_eq!(current(&world), of_the_last);

    world.press_and_let_go(enter_with_shift());
    assert_eq!(count(&world), "10000/10000+");
    assert_eq!(current(&world), Some(letters(14, 40..41)));

    world.press_and_let_go(enter());
    assert_eq!(count(&world), "1/10000+");
    assert_eq!(row_of_the_current_match(&world), "e".repeat(20));
}

#[test]
fn exactly_10_000_matches_are_counted_without_a_sign_for_more() {
    let mut world = with_the_letter_e(10_000);

    assert_eq!(count_of(&mut world, "e"), "1/10000");
}

fn with_a_holder_that_does_not_answer() -> World {
    let mut world = with_the_output(&THREE_ERRORS, ROWS_OF_THE_HISTORY);
    world.holder.answers_a_read = false;
    find(&mut world, "error");
    world.wait(MILLISECONDS_UNTIL_THE_APP_GIVES_UP);
    world
}

#[test]
fn rows_that_do_not_come_are_told_and_leave_no_count() {
    let world = with_a_holder_that_does_not_answer();

    assert_eq!(world.notice(), Some(NOT_FOUND));
    assert_eq!(count(&world), "");
}

#[test]
fn a_step_and_another_text_look_again_after_the_notice() {
    for key in [enter(), named(BACKSPACE)] {
        let mut world = with_a_holder_that_does_not_answer();
        world.holder.answers_a_read = true;

        world.press_and_let_go(key);

        assert_eq!(count(&world), "1/3", "{}", word(&world));
    }
}

fn assert_that_few_rows_are_kept(world: &World) {
    let near_the_view = 3 * usize::from(ROWS);
    let kept = world.session.count_of_kept_rows();
    assert!(kept <= near_the_view + MOST_ROWS_OF_THE_SEARCH, "{kept}");
}

fn tell_while_the_rows_are_counted(world: &mut World, told: Told) {
    world.session.take(told, world.now);
    for _ in 0..MOST_TURNS {
        let did_something = world.turn() || world.turn();
        assert_that_few_rows_are_kept(world);
        if !did_something {
            return;
        }
    }
    panic!("the rows are counted without an end");
}

fn most_rows_of_a_request(world: &World) -> u32 {
    let asked = world.holder.heard.iter().filter_map(|message| {
        if let FromViewer::ReadHistory(read) = message {
            Some(read.count)
        } else {
            None
        }
    });
    asked.max().unwrap()
}

#[test]
fn a_long_history_is_read_in_pieces_of_which_the_app_keeps_two_at_most() {
    let mut world = with_the_output(&[(1, "error"), (5_000, "error")], LONG_HISTORY);
    world.press_and_let_go(command("f"));

    tell_while_the_rows_are_counted(&mut world, Told::Text("error".to_owned()));
    assert_eq!(count(&world), "1/2");
    for wanted in ["2/2", "1/2"] {
        tell_while_the_rows_are_counted(&mut world, Told::Key(enter()));
        assert_eq!(count(&world), wanted);
    }
    world.press_and_let_go(named(ESCAPE));

    assert!(most_rows_of_a_request(&world) <= MOST_ROWS_OF_A_REQUEST);
    assert!(world.session.count_of_kept_rows() <= 3 * usize::from(ROWS));
    assert_eq!(marks(&world), []);
}

#[test]
fn a_history_that_lost_its_oldest_rows_is_searched_from_the_oldest_kept_one() {
    let mut world = World::of(tabs(1));
    world.holder.number_of_the_oldest_row = 100;
    write_the_output(&mut world, &THREE_ERRORS, ROWS_OF_THE_HISTORY);

    assert_eq!(count_of(&mut world, "error"), "1/2");
}
