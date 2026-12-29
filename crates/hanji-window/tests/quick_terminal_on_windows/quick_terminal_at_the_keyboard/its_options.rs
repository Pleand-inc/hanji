#![cfg(test)]

use std::thread;

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::Button;
use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge, QuickTerminalOptions};
use winsafe::{HWND, POINT, RECT, SIZE, SetCursorPos, co};

use super::held_keys::alone_with_the_key;
use super::{
    A, TIME_IN_WHICH_IT_WOULD_COME_OR_GO, assert_back_in, assert_hidden, edges, edges_of, is_above,
    main_window, press_the_key, quick_terminal_with_the_keyboard, show_by_the_key,
    shown_quick_terminal, strike,
};
use crate::buttons::click;
use crate::front::alone_at_the_keyboard;
use crate::orders::send;
use crate::other_program::{Got, OtherProgram};
use crate::stage::Stage;

pub const PARTLY_UNDER_THE_QUICK_TERMINAL: (POINT, SIZE) =
    (POINT { x: 100, y: 200 }, SIZE { cx: 500, cy: 450 });
const PLACE_IN_VIEW: POINT = POINT { x: 200, y: 350 };

pub fn use_the_options(stage: &Stage, options: QuickTerminalOptions) {
    send(stage, &Order::UseTheQuickTerminalOptions(options));
}

pub fn alone_with_its_options(name: &str, test: impl FnOnce(&Stage)) {
    alone_at_the_keyboard(name, |stage| {
        use_the_options(stage, QuickTerminalOptions::default());
        test(stage);
    });
}

fn use_the_place(stage: &Stage, (edge, percent): (Edge, f32)) {
    let options = QuickTerminalOptions {
        place: PlaceAtAnEdge { edge, percent },
        ..QuickTerminalOptions::default()
    };
    use_the_options(stage, options);
}

pub fn have_it_stay_without_the_keyboard(stage: &Stage) {
    let options = QuickTerminalOptions {
        hides_without_the_keyboard: false,
        ..QuickTerminalOptions::default()
    };
    use_the_options(stage, options);
}

fn free_room(stage: &Stage) -> RECT {
    let display = main_window(stage).MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST);
    display.GetMonitorInfo().unwrap().rcWork
}

fn click_into(other: &OtherProgram) {
    let place = other.window.ClientToScreen(PLACE_IN_VIEW).unwrap();
    SetCursorPos(place.x, place.y).unwrap();
    click(Button::Left);
    assert_back_in(other);
}

pub fn assert_it_stays_shown_above(shown: &HWND, (stage, other): (&Stage, &OtherProgram)) {
    thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
    assert_eq!(shown_quick_terminal(stage).as_ref(), Some(shown));
    assert!(is_above(shown, &other.window));
}

#[test]
fn it_stands_at_each_other_edge_with_its_share_of_the_other_side() {
    alone_with_the_key("quick-edges", |stage| {
        let room = free_room(stage);
        let width = (room.right - room.left) * 30 / 100;
        let height = (room.bottom - room.top) * 30 / 100;
        let of_each = [
            (
                Edge::Bottom,
                RECT {
                    top: room.bottom - height,
                    ..room
                },
            ),
            (
                Edge::Left,
                RECT {
                    right: room.left + width,
                    ..room
                },
            ),
            (
                Edge::Right,
                RECT {
                    left: room.right - width,
                    ..room
                },
            ),
        ];
        for (edge, expected) in of_each {
            use_the_place(stage, (edge, 30.0));
            thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
            assert_eq!(edges_of(&show_by_the_key(stage)), edges(expected));
            press_the_key();
            assert_hidden(stage);
        }
    });
}

#[test]
fn another_place_waits_until_it_is_shown_again() {
    alone_with_the_key("quick-another-place", |stage| {
        let room = free_room(stage);
        let height = (room.bottom - room.top) * 20 / 100;
        let shown = show_by_the_key(stage);
        let before = edges_of(&shown);

        use_the_place(stage, (Edge::Bottom, 20.0));
        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        assert_eq!(edges_of(&shown), before);
        press_the_key();
        assert_hidden(stage);

        let at_the_bottom = RECT {
            top: room.bottom - height,
            ..room
        };
        assert_eq!(edges_of(&show_by_the_key(stage)), edges(at_the_bottom));
    });
}

#[test]
fn it_stays_above_the_window_that_took_the_keyboard_and_the_next_press_gives_it_back() {
    alone_with_the_key("quick-stays", |stage| {
        let other = OtherProgram::in_front("beside", PARTLY_UNDER_THE_QUICK_TERMINAL);
        let shown = show_by_the_key(stage);
        have_it_stay_without_the_keyboard(stage);
        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);

        click_into(&other);
        assert_it_stays_shown_above(&shown, (stage, &other));
        strike(A);
        assert_eq!(other.got_until('a'), [Got::Letter('a')]);

        press_the_key();
        assert_eq!(quick_terminal_with_the_keyboard(stage), shown);
        press_the_key();
        assert_hidden(stage);
        assert_back_in(&other);
    });
}

#[test]
fn before_the_options_came_the_command_shows_nothing() {
    alone_at_the_keyboard("quick-without-options", |stage| {
        let command = Order::Act(Act::ShowOrHideTheQuickTerminal);
        send(stage, &command);
        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        assert_eq!(shown_quick_terminal(stage), None);

        use_the_options(stage, QuickTerminalOptions::default());
        send(stage, &command);
        quick_terminal_with_the_keyboard(stage);
    });
}
