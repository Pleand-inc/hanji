#![cfg(test)]

mod held_keys;
mod its_app;
mod its_keys;
mod its_options;
mod its_shape;

use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::{Button, KeyPhase, Told};
use winsafe::{
    EnumWindows, HWND, HwKbMouse, KEYBDINPUT, POINT, RECT, SIZE, SendInput, SetCursorPos, co,
};

use self::held_keys::alone_with_the_key;
use self::its_keys::KeyOfTheTest;
use crate::buttons::{click, press, release};
use crate::front::process_and_title_of_what_is_in_front;
use crate::mouse::PictureOnTheScreen;
use crate::orders::send;
use crate::other_program::{Got, OtherProgram};
use crate::stage::{Stage, told_to_the_app_in, wait_until};
use crate::windows_of_a_process::visible_windows_of;

const TITLE_OF_THE_QUICK_TERMINAL: &str = "빠른 터미널";
const CONTROL_AND_ALT: [u16; 2] = [0x1D, 0x38];
const ALT: u16 = 0x38;
const ENTER: u16 = 0x1C;
const F4: u16 = 0x3E;
const A: u16 = 0x1E;
const B: u16 = 0x30;
const CODE_OF_A: u16 = 0x00;
const CODE_OF_B: u16 = 0x0B;
const NO_KEY: [u16; 0] = [];
const SHARE_IN_PERCENT: i32 = 40;
const PIXELS_OF_A_DRAG: i32 = 150;
const TIME_IN_WHICH_IT_WOULD_COME_OR_GO: Duration = Duration::from_secs(1);

const CORNER_BELOW_THE_QUICK_TERMINAL: POINT = POINT { x: 100, y: 420 };
const SIZE_OF_A_WINDOW: SIZE = SIZE { cx: 500, cy: 250 };
const BELOW_THE_QUICK_TERMINAL: (POINT, SIZE) = (CORNER_BELOW_THE_QUICK_TERMINAL, SIZE_OF_A_WINDOW);
const PLACE_IN_THE_WINDOW: (i32, i32) = (200, 100);

#[derive(Clone, Copy)]
enum Way {
    Down,
    Up,
}

fn moved((scan_code, way): (u16, Way)) -> HwKbMouse {
    let flags = match way {
        Way::Down => co::KEYEVENTF::SCANCODE,
        Way::Up => co::KEYEVENTF::SCANCODE | co::KEYEVENTF::KEYUP,
    };
    HwKbMouse::Kb(KEYBDINPUT {
        wVk: co::VK::default(),
        wScan: scan_code,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    })
}

fn move_keys_while_held(held: &[u16], moves: &[(u16, Way)]) {
    let downs = held.iter().map(|key| (*key, Way::Down));
    let ups = held.iter().rev().map(|key| (*key, Way::Up));
    let input: Vec<HwKbMouse> = downs
        .chain(moves.iter().copied())
        .chain(ups)
        .map(moved)
        .collect();
    let taken = SendInput(&input).unwrap();
    assert_eq!(usize::try_from(taken).unwrap(), input.len());
}

fn strike(scan_code: u16) {
    move_keys_while_held(&[], &[(scan_code, Way::Down), (scan_code, Way::Up)]);
}

fn press_the_key() {
    move_keys_while_held(&CONTROL_AND_ALT, &[(ENTER, Way::Down), (ENTER, Way::Up)]);
}

fn shown_quick_terminal(stage: &Stage) -> Option<HWND> {
    visible_windows_of(stage.hanji.id())
        .into_iter()
        .find(|window| window.GetWindowText().unwrap_or_default() == TITLE_OF_THE_QUICK_TERMINAL)
}

fn main_window(stage: &Stage) -> HWND {
    visible_windows_of(stage.hanji.id())
        .into_iter()
        .find(|window| window.GetWindowText().unwrap_or_default() == "hanji")
        .unwrap()
}

fn quick_terminal_with_the_keyboard(stage: &Stage) -> HWND {
    let mut quick_terminal = None;
    wait_until(|| {
        quick_terminal = shown_quick_terminal(stage);
        quick_terminal.is_some() && quick_terminal == HWND::GetForegroundWindow()
    });
    let in_front = process_and_title_of_what_is_in_front();
    assert!(quick_terminal.is_some(), "in front is {in_front:?}");
    assert_eq!(quick_terminal, HWND::GetForegroundWindow());
    quick_terminal.unwrap()
}

fn show_by_the_key(stage: &Stage) -> HWND {
    press_the_key();
    quick_terminal_with_the_keyboard(stage)
}

fn strike_a_letter_that_its_app_gets(stage: &Stage) {
    strike(A);
    let has_arrived = wait_until(|| !codes_of_the_keys_pressed_in_it(stage).is_empty());
    let main = keys_and_states_among(stage.told());
    let its_own = keys_and_states_among(told_to_the_app_in(&stage.folder.join("quick")));
    assert!(
        has_arrived,
        "the main app was told {main:?}, and its app {its_own:?}"
    );
}

fn assert_hidden(stage: &Stage) {
    let is_hidden = wait_until(|| shown_quick_terminal(stage).is_none());
    let in_front = process_and_title_of_what_is_in_front();
    let its_own = keys_and_states_among(told_to_the_app_in(&stage.folder.join("quick")));
    assert!(
        is_hidden,
        "in front is {in_front:?}, and its app was told {its_own:?}"
    );
}

fn assert_back_in(other: &OtherProgram) {
    let is_back = wait_until(|| other.is_in_front());
    let in_front = process_and_title_of_what_is_in_front();
    assert!(is_back, "in front is {in_front:?}");
}

fn is_above(upper: &HWND, lower: &HWND) -> bool {
    let mut met = Vec::new();
    EnumWindows(|window| {
        if window == *upper || window == *lower {
            met.push(window);
        }
        true
    })
    .unwrap();
    assert_eq!(met.len(), 2);
    met.first() == Some(upper)
}

fn assert_comes_above(upper: &HWND, lower: &HWND) {
    assert!(wait_until(|| is_above(upper, lower)));
}

fn codes_of_the_pressed_keys(stage: &Stage) -> Vec<u16> {
    codes_of_the_presses_among(stage.told())
}

fn codes_of_the_keys_pressed_in_it(stage: &Stage) -> Vec<u16> {
    codes_of_the_presses_among(told_to_the_app_in(&stage.folder.join("quick")))
}

fn keys_and_states_among(told: Vec<Told>) -> Vec<Told> {
    let told = told.into_iter();
    told.filter(|told| {
        matches!(
            told,
            Told::Window(_) | Told::Key(_) | Told::ModifierKey(_) | Told::Text(_)
        )
    })
    .collect()
}

fn codes_of_the_presses_among(told: Vec<Told>) -> Vec<u16> {
    let told = told.into_iter();
    told.filter_map(|told| {
        let Told::Key(key) = told else {
            return None;
        };
        (key.phase == KeyPhase::Press).then_some(key.code)
    })
    .collect()
}

fn edges(bounds: RECT) -> [i32; 4] {
    [bounds.left, bounds.top, bounds.right, bounds.bottom]
}

fn edges_of(window: &HWND) -> [i32; 4] {
    edges(window.GetWindowRect().unwrap())
}

#[test]
fn a_press_shows_it_over_another_program_with_the_keyboard_and_the_next_press_gives_it_back() {
    alone_with_the_key("quick-over-another", |stage| {
        let main_window = main_window(stage);
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);

        show_by_the_key(stage);
        assert_comes_above(&other.window, &main_window);
        strike_a_letter_that_its_app_gets(stage);

        press_the_key();
        assert_hidden(stage);
        assert_back_in(&other);
        strike(B);
        assert_eq!(other.got_until('b'), [Got::Letter('b')]);
        assert_eq!(codes_of_the_pressed_keys(stage), NO_KEY);
    });
}

#[test]
fn a_key_struck_right_after_its_first_showing_goes_to_its_app_alone() {
    alone_with_the_key("quick-first-key", |stage| {
        show_by_the_key(stage);
        strike(A);

        let has_arrived = wait_until(|| {
            let in_it = codes_of_the_keys_pressed_in_it(stage);
            !in_it.is_empty() || !codes_of_the_pressed_keys(stage).is_empty()
        });
        let in_it = codes_of_the_keys_pressed_in_it(stage);
        assert!(has_arrived);
        assert_eq!(
            (in_it, codes_of_the_pressed_keys(stage)),
            (vec![CODE_OF_A], Vec::new())
        );
    });
}

#[test]
fn it_takes_the_keyboard_from_the_main_window_and_gives_it_back() {
    alone_with_the_key("quick-over-the-main", |stage| {
        show_by_the_key(stage);
        assert!(wait_until(|| !stage.last_state(|_| true).is_active));
        strike_a_letter_that_its_app_gets(stage);

        press_the_key();
        assert_hidden(stage);
        assert!(wait_until(|| stage.last_state(|_| true).is_active));
        strike(B);
        assert!(wait_until(|| !codes_of_the_pressed_keys(stage).is_empty()));
        let main = keys_and_states_among(stage.told());
        let its_own = keys_and_states_among(told_to_the_app_in(&stage.folder.join("quick")));
        assert_eq!(
            codes_of_the_pressed_keys(stage),
            [CODE_OF_B],
            "the main app was told {main:?}, and its app {its_own:?}"
        );
    });
}

#[test]
fn a_minimised_main_window_stays_minimised() {
    alone_with_the_key("quick-minimised", |stage| {
        let main_window = main_window(stage);
        main_window.ShowWindowAsync(co::SW::MINIMIZE).unwrap();
        assert!(wait_until(|| main_window.IsIconic()));

        show_by_the_key(stage);
        assert!(main_window.IsIconic());
    });
}

#[test]
fn a_held_key_is_one_press() {
    alone_with_the_key("quick-held", |stage| {
        let mut moves = vec![(ENTER, Way::Down); 6];
        moves.push((ENTER, Way::Up));
        move_keys_while_held(&CONTROL_AND_ALT, &moves);
        let shown = quick_terminal_with_the_keyboard(stage);

        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        assert_eq!(shown_quick_terminal(stage), Some(shown));
    });
}

#[test]
fn a_second_press_before_it_is_in_view_leaves_it_hidden() {
    alone_with_the_key("quick-two-presses", |stage| {
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        let twice = [
            (ENTER, Way::Down),
            (ENTER, Way::Up),
            (ENTER, Way::Down),
            (ENTER, Way::Up),
        ];
        move_keys_while_held(&CONTROL_AND_ALT, &twice);

        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        assert_eq!(shown_quick_terminal(stage), None);
        assert_back_in(&other);
        strike(A);
        assert_eq!(other.got_until('a'), [Got::Letter('a')]);
    });
}

#[test]
fn when_the_window_of_before_was_closed_the_main_window_stays_behind_the_next_one() {
    alone_with_the_key("quick-closed-before", |stage| {
        let main_window = main_window(stage);
        let next = OtherProgram::in_front("next", BELOW_THE_QUICK_TERMINAL);
        let before = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        show_by_the_key(stage);
        drop(before);

        press_the_key();
        assert_hidden(stage);
        assert_back_in(&next);
        assert_comes_above(&next.window, &main_window);
        strike(A);
        assert_eq!(next.got_until('a'), [Got::Letter('a')]);
        assert_eq!(codes_of_the_pressed_keys(stage), NO_KEY);
    });
}

#[test]
fn alt_with_f4_hides_it_as_the_key_does_and_the_main_window_stays_open() {
    alone_with_the_key("quick-alt-f4", |stage| {
        let main_window = main_window(stage);
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        show_by_the_key(stage);

        move_keys_while_held(&[ALT], &[(F4, Way::Down), (F4, Way::Up)]);
        assert_hidden(stage);
        assert_back_in(&other);
        strike(A);
        assert_eq!(other.got_until('a'), [Got::Letter('a')]);
        assert!(main_window.IsWindowVisible());

        show_by_the_key(stage);
    });
}

#[test]
fn a_click_into_another_program_hides_it_and_leaves_the_keyboard_there() {
    alone_with_the_key("quick-click-another", |stage| {
        let clicked = OtherProgram::in_front("clicked", BELOW_THE_QUICK_TERMINAL);
        let beside = (POINT { x: 620, y: 420 }, SIZE { cx: 300, cy: 200 });
        let before = OtherProgram::in_front("before", beside);
        show_by_the_key(stage);
        strike_a_letter_that_its_app_gets(stage);

        let (x, y) = PLACE_IN_THE_WINDOW;
        let place = clicked.window.ClientToScreen(POINT { x, y }).unwrap();
        SetCursorPos(place.x, place.y).unwrap();
        click(Button::Left);
        assert_hidden(stage);
        assert_back_in(&clicked);
        strike(A);
        assert_eq!(clicked.got_until('a'), [Got::Letter('a')]);
        assert!(!before.is_in_front());
    });
}

#[test]
fn a_click_into_the_main_window_hides_it_and_leaves_the_keyboard_there() {
    alone_with_the_key("quick-click-main", |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(
            stage,
            CORNER_BELOW_THE_QUICK_TERMINAL,
            SIZE_OF_A_WINDOW,
        );
        show_by_the_key(stage);
        strike_a_letter_that_its_app_gets(stage);

        picture.point_at(PLACE_IN_THE_WINDOW);
        click(Button::Left);
        assert_hidden(stage);
        assert!(wait_until(|| stage.last_state(|_| true).is_active));
        strike(B);
        assert!(wait_until(|| !codes_of_the_pressed_keys(stage).is_empty()));
        assert_eq!(codes_of_the_pressed_keys(stage), [CODE_OF_B]);
    });
}

#[test]
fn it_stands_at_the_top_of_the_room_that_the_taskbar_leaves_with_its_share_of_the_height() {
    alone_with_the_key("quick-place", |stage| {
        let display = main_window(stage).MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST);
        let room = display.GetMonitorInfo().unwrap().rcWork;
        let height = (room.bottom - room.top) * SHARE_IN_PERCENT / 100;

        let shown = show_by_the_key(stage);
        let expected = RECT {
            bottom: room.top + height,
            ..room
        };
        assert_eq!(edges_of(&shown), edges(expected));
    });
}

#[test]
fn it_has_no_frame_and_a_drag_in_it_or_at_its_edge_does_not_move_it() {
    alone_with_the_key("quick-fixed", |stage| {
        let shown = show_by_the_key(stage);
        let frame = co::WS::CAPTION | co::WS::THICKFRAME | co::WS::SYSMENU;
        assert!(!shown.style().has(frame), "{}", shown.style());

        let before = edges_of(&shown);
        let [left, top, _, bottom] = before;
        for row in [top + 5, bottom - 1] {
            SetCursorPos(left + 50, row).unwrap();
            press(Button::Left);
            SetCursorPos(left + 50, row + PIXELS_OF_A_DRAG).unwrap();
            thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
            release(Button::Left);
            assert_eq!(edges_of(&shown), before);
        }
    });
}

#[test]
fn it_opens_over_a_window_as_large_as_the_screen_that_stays_as_it_is() {
    alone_with_the_key("quick-full-screen", |stage| {
        let display = main_window(stage).MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST);
        let screen = display.GetMonitorInfo().unwrap().rcMonitor;
        let corner = POINT {
            x: screen.left,
            y: screen.top,
        };
        let size = SIZE {
            cx: screen.right - screen.left,
            cy: screen.bottom - screen.top,
        };
        let other = OtherProgram::in_front_without_a_frame("full", (corner, size));

        let shown = show_by_the_key(stage);
        assert_comes_above(&shown, &other.window);
        assert_comes_above(&other.window, &main_window(stage));
        assert_eq!(edges_of(&other.window), edges(screen));
        assert!(other.window.IsWindowVisible() && !other.window.IsIconic());
    });
}

#[test]
fn neither_the_taskbar_nor_alt_with_tab_is_given_it() {
    alone_with_the_key("quick-lists", |stage| {
        let shown = show_by_the_key(stage);
        assert!(shown.style_ex().has(co::WS_EX::TOOLWINDOW));
        assert!(!shown.style_ex().has(co::WS_EX::APPWINDOW));
        assert!(!main_window(stage).style_ex().has(co::WS_EX::TOOLWINDOW));
    });
}

#[test]
fn it_goes_with_the_main_window_and_the_key_is_given_back() {
    alone_with_the_key("quick-ends", |stage| {
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        show_by_the_key(stage);
        send(stage, &Order::Act(Act::CloseTheWindow));
        assert!(wait_until(|| {
            let window = HWND::FindWindow(None, Some(TITLE_OF_THE_QUICK_TERMINAL));
            window.unwrap_or_default().is_none()
        }));

        let the_key = (co::MOD::CONTROL | co::MOD::ALT, co::VK::RETURN);
        assert!(wait_until(|| KeyOfTheTest::registered(the_key).is_ok()));

        other.come_to_the_front();
        press_the_key();
        let in_front = process_and_title_of_what_is_in_front();
        strike(A);
        assert_eq!(
            other.got_until('a'),
            [Got::Enter, Got::Letter('a')],
            "after the press, in front was {in_front:?}"
        );
    });
}
