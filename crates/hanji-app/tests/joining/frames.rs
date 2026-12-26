#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::screen::CursorShape;
use hanji_protocol::terminal::{Status, StatusRecord};
use hanji_protocol::viewer::FromViewer;

use crate::pressed_keys::control;
use crate::world::{ROWS, World, row_of, tabs};

fn count_of_the_pictures(world: &World) -> usize {
    let is_a_picture = |order: &&Order| matches!(order, Order::Draw { .. });
    world.orders.iter().filter(is_a_picture).count()
}

fn terminals_taken(world: &World) -> Vec<TerminalNumber> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Taken(taken) = message {
                Some(taken.terminal)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_status_and_output_that_change_nothing_shown_make_no_picture() {
    let mut world = World::of(tabs(2));
    world.show(10, &["text"]);
    world.forget();
    world.wait(60_000);
    world.show(20, &["in the background"]);
    assert_eq!(count_of_the_pictures(&world), 0);
}

#[test]
fn a_picture_that_waited_shows_the_last_rows_and_the_holder_waits_for_it() {
    let mut world = World::of(tabs(1));
    world.draws = false;
    world.forget();
    for text in ["one", "two", "three"] {
        world.show(10, &[text]);
    }
    assert_eq!(count_of_the_pictures(&world), 1);
    assert_eq!(terminals_taken(&world), [TerminalNumber(10)]);
    world.end_the_last_picture();
    assert_eq!(count_of_the_pictures(&world), 2);
    assert_eq!(world.rows_shown(0)[0], "three");
    assert_eq!(terminals_taken(&world).len(), 3);
}

#[test]
fn the_rows_and_the_cursor_of_one_change_are_in_one_picture() {
    let mut world = World::of(tabs(1));
    world.cursor = (0, 3);
    let mut hidden = world.screen_of(10, Vec::new());
    hidden.cursor.is_shown = false;
    world.show_the_screen(hidden);
    world.forget();
    world.cursor = (ROWS - 1, 4);
    let rows = vec![row_of("last"); usize::from(ROWS)];
    world.show_rows(10, rows);
    assert_eq!(count_of_the_pictures(&world), 1);
    assert_eq!(world.rows_shown(0), vec!["last"; usize::from(ROWS)]);
}

#[test]
fn a_key_goes_to_the_holder_while_no_picture_is_drawn() {
    let mut world = World::of(tabs(1));
    world.draws = false;
    world.show(10, &["text"]);
    world.forget();
    world.press_and_let_go(control("c"));
    assert_eq!(world.typed(10), "\u{3}");
}

#[test]
fn a_hidden_window_asks_for_no_rows_and_wakes_nobody() {
    let mut world = World::of(tabs(2));
    let mut blinking = world.screen_of(10, vec![row_of("text")]);
    blinking.cursor.shape = CursorShape::Block;
    blinking.cursor.blinks = Some(true);
    world.show_the_screen(blinking);
    world.forget();
    world.change_the_window(|window| window.is_visible = false);
    let is_an_empty_show = |message: &FromViewer| matches!(message, FromViewer::Show(show) if show.terminals.is_empty());
    assert!(world.holder.heard.iter().any(is_an_empty_show));
    assert_eq!(world.session.longest_wait(world.now), None);
    world.show(10, &["written meanwhile"]);
    assert_eq!(count_of_the_pictures(&world), 0);
    world.change_the_window(|window| window.is_visible = true);
    assert_eq!(count_of_the_pictures(&world), 1);
    assert_eq!(world.rows_shown(0)[0], "written meanwhile");
}

#[test]
fn an_agent_behind_a_hidden_window_is_announced() {
    let mut world = World::of(tabs(2));
    world.change_the_window(|window| window.is_visible = false);
    world.forget();
    world.report(
        20,
        StatusRecord {
            status: Status::Error,
            ..World::record()
        },
    );
    assert_eq!(world.announced(), ["탭 2: 오류"]);
    assert_eq!(count_of_the_pictures(&world), 0);
}
