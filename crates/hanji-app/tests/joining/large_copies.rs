#![cfg(test)]

use hanji_configuration::pipe::told::{Modifier, Modifiers, Mouse, MousePhase, Told};
use hanji_protocol::numbers::Size;
use hanji_protocol::screen::Screen;

use crate::world::{ROWS, World, cell, row_of, tabs};

const SHIFT: &[Modifier] = &[Modifier::Shift];
const TOO_LARGE: &str = "8MB보다 큰 글은 복사할 수 없어요. 더 짧게 선택해 주세요";
const ROWS_WITH_8_000_000_BYTES: u16 = 8_000;
const MOST_TURNS_OF_A_LARGE_COPY: usize = 100_000;

fn let_go_with_shift(world: &mut World) {
    let mouse = world.mouse((MousePhase::Release, 1), cell(0, 0));
    let with_shift = Told::Mouse(Mouse {
        modifiers: Modifiers::of(SHIFT),
        ..mouse
    });
    world.session.take(with_shift, world.now);
}

#[test]
fn a_selection_of_8_000_001_bytes_is_told_and_leaves_the_clipboard() {
    let mut world = World::of(tabs(1));
    let row_with_999_bytes = row_of(&"a".repeat(999));
    let rows_of_the_history = usize::from(ROWS_WITH_8_000_000_BYTES);
    world.holder.history = vec![row_with_999_bytes.clone(); rows_of_the_history];
    world.first_row = u64::from(ROWS_WITH_8_000_000_BYTES);
    let screen = world.screen_of(10, vec![row_with_999_bytes]);
    world.show_the_screen(Screen {
        size: Size {
            columns: 1_000,
            rows: ROWS,
        },
        ..screen
    });
    let every_row = f32::from(ROWS_WITH_8_000_000_BYTES);
    world.turn_the_wheel(every_row, (cell(0, 0), &[]));
    world.click(2, (cell(0, 0), &[]));
    world.turn_the_wheel(-every_row, (cell(0, 0), &[]));
    world.forget();
    world.press_at(1, (cell(0, 0), SHIFT));
    let_go_with_shift(&mut world);
    for _ in 0..MOST_TURNS_OF_A_LARGE_COPY {
        if world.notice().is_some() || !world.copied().is_empty() {
            break;
        }
        world.turn();
    }
    assert_eq!(world.notice(), Some(TOO_LARGE));
    assert_eq!(world.copied(), [""; 0]);
}
