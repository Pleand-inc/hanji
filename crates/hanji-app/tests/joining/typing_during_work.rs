#![cfg(test)]

use hanji_configuration::pipe::told::Told;

use crate::pressed_keys::{command, control};
use crate::world::{COLUMNS, ROWS, World, row_of, tabs};

const SCREENS_WITHOUT_A_PAUSE: usize = 200;
const LAST_ROW_OF_THE_OUTPUT: &str = "the last";

#[test]
fn a_letter_before_the_new_tab_is_there_goes_to_the_terminal_that_was_focused() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(command("t"));
    world.wait(1_000);
    world.type_text("a");
    assert_eq!(world.holder.typed_into(10), b"a");
    world.wait(1_000);
    world.holder.take_the_tabs(tabs(2));
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.holder.typed_into(20), b"");
    assert_eq!(world.typed(10), "a");
}

#[test]
fn a_key_goes_to_the_holder_before_the_output_that_comes_without_a_pause_is_read() {
    let mut world = World::of(tabs(1));
    world.show(10, &["the first"]);
    world.forget();
    let full = row_of(&"x".repeat(usize::from(COLUMNS)));
    for _ in 0..SCREENS_WITHOUT_A_PAUSE {
        let screen = world.screen_of(10, vec![full.clone(); usize::from(ROWS)]);
        world.holder.show(screen);
    }
    let last = world.screen_of(10, vec![row_of(LAST_ROW_OF_THE_OUTPUT)]);
    world.holder.show(last);
    world.holder.advance();
    let key = Told::Key(control("c"));
    world.session.take(key, world.now);
    world.turn();
    assert_eq!(world.typed(10), "\u{3}");
    assert_ne!(world.rows_shown(0)[0], LAST_ROW_OF_THE_OUTPUT);
    world.settle();
    assert_eq!(world.rows_shown(0)[0], LAST_ROW_OF_THE_OUTPUT);
}
