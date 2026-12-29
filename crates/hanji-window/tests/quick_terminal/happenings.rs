#![cfg(test)]

use hanji_window::happening::Message;
use hanji_window::quick_terminal::happening::Happening;

const WM_SIZE: u32 = 0x0005;
const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const WM_HOTKEY: u32 = 0x0312;

fn told_by(number: u32) -> Option<Happening> {
    Happening::told_by(Message {
        number,
        first: 0,
        second: 0,
    })
}

#[test]
fn each_message_that_the_quick_terminal_answers_tells_what_happened() {
    let told = [
        (WM_HOTKEY, Happening::TheKeyWasPressed),
        (WM_CLOSE, Happening::TheCloseWasAsked),
        (WM_MOUSEACTIVATE, Happening::AClickWillActivateIt),
        (WM_SETFOCUS, Happening::TheKeyboardMoved),
        (WM_KILLFOCUS, Happening::TheKeyboardMoved),
        (WM_DISPLAYCHANGE, Happening::TheDisplaysChanged),
        (WM_PAINT, Happening::Paint),
    ];
    for (number, happening) in told {
        assert_eq!(told_by(number), Some(happening), "{number:#06x}");
    }
    assert_eq!(told_by(WM_SIZE), None);
}

#[test]
fn windows_closes_and_paints_nothing_by_itself_and_goes_on_with_a_click() {
    let kept = [
        Happening::TheKeyWasPressed,
        Happening::TheCloseWasAsked,
        Happening::Paint,
    ];
    assert_eq!(kept.map(Happening::is_kept_from_windows), [true; 3]);
    let passed_on = [
        Happening::AClickWillActivateIt,
        Happening::TheKeyboardMoved,
        Happening::TheDisplaysChanged,
    ];
    assert_eq!(passed_on.map(Happening::is_kept_from_windows), [false; 3]);
}
