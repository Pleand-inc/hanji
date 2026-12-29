#![cfg(test)]

use hanji_configuration::pipe::told::Clipboard;
use hanji_protocol::screen::{Mode, Modes, MouseReports};
use hanji_protocol::viewer::InputSource;

use crate::pressed_keys::{command, letter};
use crate::world::{World, cell, modes, tabs};

#[test]
fn a_key_a_turn_of_the_wheel_a_press_and_a_paste_are_typed_and_the_rest_is_a_report() {
    let mut world = World::of(tabs(1));
    world.use_modes(
        10,
        Modes {
            mouse: MouseReports::AllMotion,
            ..modes(&[Mode::MouseInTheSgrForm, Mode::FocusIsReported])
        },
    );
    world.forget();
    world.press_and_let_go(letter("a"));
    world.turn_the_wheel(1.0, (cell(1, 4), &[]));
    world.press_at(1, (cell(1, 4), &[]));
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text("ls".to_owned()));
    world.drag_to((cell(2, 4), &[]));
    world.let_go_at(1, (cell(2, 4), &[]));
    world.move_to((cell(3, 4), &[]));
    world.change_the_window(|window| window.is_active = false);
    let wanted = [
        (InputSource::Typed, "a"),
        (InputSource::Typed, "\u{1B}[<64;2;5M"),
        (InputSource::Typed, "\u{1B}[<0;2;5M"),
        (InputSource::Typed, "ls"),
        (InputSource::Report, "\u{1B}[<32;3;5M"),
        (InputSource::Report, "\u{1B}[<0;3;5m"),
        (InputSource::Report, "\u{1B}[<35;4;5M"),
        (InputSource::Report, "\u{1B}[O"),
    ]
    .map(|(source, bytes)| (source, bytes.as_bytes().to_vec()));
    assert_eq!(world.holder.inputs_of(10), wanted);
}
