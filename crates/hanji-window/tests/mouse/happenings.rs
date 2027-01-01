#![cfg(test)]

use hanji_configuration::pipe::told::Button;
use hanji_window::happening::{Happening, Message, OfTheMouse};
use hanji_window::pixel::Pixel;

const WM_DESTROY: u32 = 0x0002;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u16 = 0x0201;
const WM_RBUTTONDOWN: u16 = 0x0204;
const WM_MBUTTONDOWN: u16 = 0x0207;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_XBUTTONDOWN: u16 = 0x020B;
const WM_XBUTTONUP: u16 = 0x020C;
const WM_MOUSELEAVE: u32 = 0x02A3;

const HTCLIENT: i16 = 1;
const HTCAPTION: i16 = 2;

const PIXEL: Pixel = Pixel { x: 300, y: 40 };
const PIXEL_BEFORE_THE_WINDOW: Pixel = Pixel { x: -7, y: -260 };

fn joined(low: i16, high: i16) -> u32 {
    let [first, second] = low.to_le_bytes();
    let [third, fourth] = high.to_le_bytes();
    u32::from_le_bytes([first, second, third, fourth])
}

fn of_the_mouse(number: u32, first: u32, second: u32) -> Option<OfTheMouse> {
    let message = Message {
        number,
        first: usize::try_from(first).unwrap(),
        second: isize::try_from(second.cast_signed()).unwrap(),
    };
    message.happening().map(|happening| {
        let Happening::Mouse(happened) = happening else {
            panic!("the mouse was awaited of {message:?}");
        };
        happened
    })
}

fn at(number: u16, pixel: Pixel) -> Option<OfTheMouse> {
    of_the_mouse(number.into(), 0, joined(pixel.x, pixel.y))
}

#[test]
fn each_of_the_three_buttons_goes_down_a_second_time_as_the_first_and_comes_up() {
    let buttons = [
        (WM_LBUTTONDOWN, Button::Left),
        (WM_RBUTTONDOWN, Button::Right),
        (WM_MBUTTONDOWN, Button::Middle),
    ];
    for (down, button) in buttons {
        let up = down + 1;
        let down_again = down + 2;
        assert_eq!(
            [down, down_again, up].map(|number| at(number, PIXEL)),
            [
                Some(OfTheMouse::Pressed(button, PIXEL)),
                Some(OfTheMouse::Pressed(button, PIXEL)),
                Some(OfTheMouse::Released(button, PIXEL)),
            ]
        );
    }
}

#[test]
fn the_message_that_a_window_is_destroyed_ends_it_and_a_move_does_not() {
    let ends = [WM_DESTROY, WM_MOUSEMOVE].map(|number| {
        let message = Message {
            number,
            first: 0,
            second: 0,
        };
        message.ends_the_window()
    });
    assert_eq!(ends, [true, false]);
}

#[test]
fn a_button_at_the_side_of_the_mouse_is_not_told() {
    assert_eq!(
        [WM_XBUTTONDOWN, WM_XBUTTONUP].map(|number| at(number, PIXEL)),
        [None, None]
    );
}

#[test]
fn a_move_is_read_with_a_place_before_the_window_too() {
    for pixel in [PIXEL, PIXEL_BEFORE_THE_WINDOW] {
        assert_eq!(
            of_the_mouse(WM_MOUSEMOVE, 0, joined(pixel.x, pixel.y)),
            Some(OfTheMouse::Moved(pixel))
        );
    }
}

#[test]
fn a_turn_is_read_without_the_keys_and_the_buttons_that_windows_puts_beside_it() {
    let shift_and_the_left_button = 5;
    for by in [120, -120, 360, 60] {
        assert_eq!(
            of_the_mouse(
                WM_MOUSEWHEEL,
                joined(shift_and_the_left_button, by),
                joined(PIXEL.x, PIXEL.y)
            ),
            Some(OfTheMouse::Turned {
                by,
                on_the_screen: PIXEL
            })
        );
    }
}

#[test]
fn a_press_in_the_picture_and_not_one_on_the_title_is_awaited_as_the_one_that_activates() {
    let activation =
        |part, press: u16| of_the_mouse(WM_MOUSEACTIVATE, 0, joined(part, press.cast_signed()));
    assert_eq!(
        activation(HTCLIENT, WM_RBUTTONDOWN),
        Some(OfTheMouse::WillActivateBy(Button::Right))
    );
    assert_eq!(activation(HTCAPTION, WM_LBUTTONDOWN), None);
    assert_eq!(activation(HTCLIENT, WM_XBUTTONDOWN), None);
}

#[test]
fn the_pointer_that_leaves_is_told() {
    assert_eq!(of_the_mouse(WM_MOUSELEAVE, 0, 0), Some(OfTheMouse::Left));
}
