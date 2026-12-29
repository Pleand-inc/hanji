#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::screen::{Mode, Modes, MouseReports};

use super::opened::{SHELL, in_the_cell, shown};
use crate::world::{World, modes};

const ROWS_OF_THE_HISTORY: u64 = 100;

fn with_a_history() -> World {
    let mut world = shown();
    world.write_numbered_rows(SHELL, ROWS_OF_THE_HISTORY);
    world.forget();
    world
}

#[test]
fn a_double_click_selects_a_word() {
    let mut world = shown();
    world.show(SHELL, &["all done now"]);

    world.click(2, (in_the_cell(5, 0), &[]));

    assert_eq!(world.copied(), ["done"]);
}

#[test]
fn a_click_with_command_opens_an_address() {
    let mut world = shown();
    world.show(SHELL, &["https://example.org/a"]);
    let on_the_address = (in_the_cell(3, 0), &[Modifier::Command][..]);

    world.move_to(on_the_address);
    world.click(1, on_the_address);

    let opens_it = |order: &Order| matches!(order, Order::Open { address, .. } if address == "https://example.org/a");
    assert!(world.orders.iter().any(opens_it));
}

#[test]
fn the_wheel_shows_the_history_and_comes_back() {
    let mut world = with_a_history();

    world.turn_the_wheel(3.0, (in_the_cell(1, 1), &[]));
    assert_eq!(world.rows_shown(0)[0], "row 97");
    world.turn_the_wheel(-3.0, (in_the_cell(1, 1), &[]));

    assert_eq!(world.rows_shown(0)[0], "row 100");
}

#[test]
fn a_program_that_asked_for_the_mouse_gets_a_click() {
    let mut world = shown();
    world.use_modes(
        SHELL,
        Modes {
            mouse: MouseReports::Presses,
            ..modes(&[Mode::MouseInTheSgrForm])
        },
    );
    world.forget();

    world.click(1, (in_the_cell(1, 2), &[]));

    assert_eq!(world.typed(SHELL), "\u{1B}[<0;2;3M\u{1B}[<0;2;3m");
}
