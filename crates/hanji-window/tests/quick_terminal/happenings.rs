#![cfg(test)]

use hanji_window::happening::Message;
use hanji_window::quick_terminal::happening::{Happening, TIMER_OF_A_PRESS_THAT_WAITS};
use hanji_window::typing::Held;

const WM_SIZE: u32 = 0x0005;
const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const WM_TIMER: u32 = 0x0113;
const WM_HOTKEY: u32 = 0x0312;
const NOTHING_HELD: Held = Held {
    shift: false,
    control: false,
    alt: false,
};
const A_PRESS_WITHOUT_A_MODIFIER: Happening = Happening::TheKeyWasPressed { held: NOTHING_HELD };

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
        (WM_HOTKEY, A_PRESS_WITHOUT_A_MODIFIER),
        (WM_CLOSE, Happening::TheCloseWasAsked),
        (WM_MOUSEACTIVATE, Happening::AClickWillActivateIt),
        (WM_SETFOCUS, Happening::TheKeyboardMoved),
        (WM_KILLFOCUS, Happening::TheKeyboardMoved),
        (WM_DISPLAYCHANGE, Happening::TheDisplaysChanged),
        (WM_TIMER, Happening::Tick),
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
        A_PRESS_WITHOUT_A_MODIFIER,
        Happening::TheCloseWasAsked,
        Happening::Paint,
    ];
    assert_eq!(kept.map(Happening::is_kept_from_windows), [true; 3]);
    let passed_on = [
        Happening::AClickWillActivateIt,
        Happening::TheKeyboardMoved,
        Happening::TheDisplaysChanged,
        Happening::Tick,
        Happening::ThePressHasWaitedLongEnough,
    ];
    assert_eq!(passed_on.map(Happening::is_kept_from_windows), [false; 5]);
}

#[test]
fn a_press_tells_the_modifiers_that_windows_names_beside_the_key() {
    let enter = 0x0D << 16;
    let held = [
        (
            0x0001,
            Held {
                alt: true,
                ..NOTHING_HELD
            },
        ),
        (
            0x0002,
            Held {
                control: true,
                ..NOTHING_HELD
            },
        ),
        (
            0x0004,
            Held {
                shift: true,
                ..NOTHING_HELD
            },
        ),
    ];
    for (modifier, held) in held {
        let told = Happening::told_by(Message {
            number: WM_HOTKEY,
            first: 1,
            second: enter | modifier,
        });
        assert_eq!(told, Some(Happening::TheKeyWasPressed { held }));
    }
}

#[test]
fn the_timer_of_a_press_that_waits_is_no_tick() {
    let told = Happening::told_by(Message {
        number: WM_TIMER,
        first: TIMER_OF_A_PRESS_THAT_WAITS,
        second: 0,
    });
    assert_eq!(told, Some(Happening::ThePressHasWaitedLongEnough));
}
