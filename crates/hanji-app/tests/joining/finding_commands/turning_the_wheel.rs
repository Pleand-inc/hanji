#![cfg(test)]

use hanji_protocol::screen::{Mode, Modes, MouseReports};
use hanji_protocol::tabs::TabChange;

use super::palette::{NEW_TAB, TAB_AFTER, is_open, on_the_row, opened_over, rows};
use super::pressing::on_the_terminal_under_the_palette;
use crate::pressed_keys::{ENTER, named};
use crate::typing::changes;
use crate::world::{modes, no_modes, tabs};

const ROWS_OF_A_TURN: f32 = 5.0;
const ROWS_OF_THE_HISTORY: u64 = 1_000;

#[test]
fn the_wheel_scrolls_the_list_under_it_or_the_terminal_and_chooses_nothing() {
    let mut world = opened_over(tabs(1));
    world.write_numbered_rows(10, ROWS_OF_THE_HISTORY);
    let in_the_list = on_the_row(&world, TAB_AFTER);
    let on_the_terminal = on_the_terminal_under_the_palette(&world);
    let shown = world.rows_shown(0);

    world.turn_the_wheel(-ROWS_OF_A_TURN, (in_the_list, &[]));
    assert!(!rows(&world).contains(&NEW_TAB), "{:?}", rows(&world));
    assert_eq!(world.rows_shown(0), shown);
    world.turn_the_wheel(ROWS_OF_A_TURN, (on_the_terminal, &[]));
    assert_ne!(world.rows_shown(0), shown);

    assert!(is_open(&world));
    world.press_and_let_go(named(ENTER));
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
}

#[test]
fn no_program_gets_a_turn_of_the_wheel_beside_the_palette() {
    let takes_the_mouse = Modes {
        mouse: MouseReports::Presses,
        ..no_modes()
    };
    let takes_cursor_keys = modes(&[Mode::WheelSendsCursorKeys]);
    for held in [takes_the_mouse, takes_cursor_keys] {
        let mut world = opened_over(tabs(1));
        world.use_the_alternate_screen(10, (held, &["a page"]));
        world.forget_the_messages();
        let point = on_the_terminal_under_the_palette(&world);

        world.turn_the_wheel(ROWS_OF_A_TURN, (point, &[]));

        assert!(is_open(&world));
        assert_eq!(world.typed(10), "");
    }
}
