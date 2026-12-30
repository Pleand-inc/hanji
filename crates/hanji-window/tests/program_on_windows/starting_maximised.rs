#![cfg(test)]

use std::fs;
use std::os::windows::process::CommandExt;
use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::order::{OpeningOfTheWindow, Order};
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::{Told, WindowState};
use winsafe::{HWND, RECT, WINDOWPLACEMENT, co};

use super::orders::send;
use super::stage::{Stage, command_of, wait_until};
use super::windows_of_a_process::visible_windows_of;

const SHOW_NORMAL: u16 = 1;
const SHOW_MINIMIZED: u16 = 2;
const SHOW_MINIMIZED_WITHOUT_ACTIVATION: u16 = 7;
const TIME_OF_THE_READING: Duration = Duration::from_secs(1);
const TIME_IN_WHICH_A_WINDOW_WOULD_CHANGE: Duration = Duration::from_secs(1);

fn opening(fills_its_screen: bool) -> Order {
    Order::OpenTheWindow(OpeningOfTheWindow { fills_its_screen })
}

fn started_with(name: &str, orders: &[Order]) -> Stage {
    Stage::start_by((name, "programs"), orders, command_of)
}

fn maximised_by_a_start_that_asks(name: &str, way: u16) -> Stage {
    Stage::start_by((name, "programs"), &[opening(true)], |program| {
        let mut command = command_of(program);
        command.show_window(way);
        command
    })
}

fn first_seen(stage: &Stage) -> HWND {
    let mut seen = None;
    wait_until(|| {
        seen = visible_windows_of(stage.hanji.id()).pop();
        seen.is_some()
    });
    seen.unwrap()
}

fn look_of(window: &HWND) -> String {
    let mut placement = WINDOWPLACEMENT::default();
    let told = window.GetWindowPlacement(&mut placement);
    format!(
        "maximised {}, minimised {}, at {}, placement {told:?}: {} with {}",
        window.IsZoomed(),
        window.IsIconic(),
        window.GetWindowRect().unwrap(),
        placement.showCmd,
        placement.flags
    )
}

fn size_of(bounds: RECT) -> (i32, i32) {
    (bounds.right - bounds.left, bounds.bottom - bounds.top)
}

fn is_minimised_or_has_no_inside_yet(window: &HWND) -> bool {
    window.IsIconic() || size_of(window.GetClientRect().unwrap()) == (0, 0)
}

fn sizes_told_while_visible(stage: &Stage) -> Vec<Size> {
    let told = stage.told().into_iter();
    told.filter_map(|told| {
        if let Told::Window(WindowState {
            size,
            is_visible: true,
            ..
        }) = told
        {
            Some(size)
        } else {
            None
        }
    })
    .collect()
}

fn assert_fills_the_room_beside_the_taskbar(window: &HWND) {
    assert!(window.IsZoomed(), "{}", look_of(window));
    let display = window.MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST);
    let room = display.GetMonitorInfo().unwrap().rcWork;
    let picture = window
        .ClientToScreenRc(window.GetClientRect().unwrap())
        .unwrap();
    let is_inside = room.left <= picture.left
        && room.top <= picture.top
        && picture.right <= room.right
        && picture.bottom <= room.bottom;
    assert!(is_inside, "{picture} in {room}, {}", look_of(window));
    assert_eq!(picture.right - picture.left, room.right - room.left);
}

fn first_seen_is_maximised(stage: &Stage) {
    let window = first_seen(stage);
    assert_fills_the_room_beside_the_taskbar(&window);
    stage.last_state(|state| state.is_visible);
    thread::sleep(TIME_IN_WHICH_A_WINDOW_WOULD_CHANGE);
    let sizes = sizes_told_while_visible(stage);
    let last = sizes.last().unwrap();
    assert!(sizes.iter().all(|size| size == last), "{sizes:?}");
    assert_fills_the_room_beside_the_taskbar(&window);
}

#[test]
fn the_window_is_maximised_from_the_first_moment_that_it_is_seen() {
    first_seen_is_maximised(&started_with("maximised", &[opening(true)]));
}

#[test]
fn a_start_that_asks_for_a_window_as_usual_leaves_it_maximised() {
    let stage = maximised_by_a_start_that_asks("maximised-as-usual", SHOW_NORMAL);
    first_seen_is_maximised(&stage);
}

#[test]
fn a_restored_window_has_the_size_of_a_start_without_the_option() {
    let without_the_option = started_with("restored-without", &[opening(false)]);
    without_the_option.last_state(|state| state.is_visible);
    let bounds = first_seen(&without_the_option).GetWindowRect().unwrap();
    drop(without_the_option);

    let stage = started_with("restored", &[opening(true)]);
    let window = first_seen(&stage);
    stage.last_state(|state| state.is_visible);
    let maximised = size_of(window.GetWindowRect().unwrap());
    window.ShowWindowAsync(co::SW::RESTORE).unwrap();

    let has_left_its_place = || size_of(window.GetWindowRect().unwrap()) != maximised;
    let is_restored = wait_until(|| !window.IsZoomed() && has_left_its_place());
    assert!(is_restored, "{}", look_of(&window));
    let restored = window.GetWindowRect().unwrap();
    assert_eq!(size_of(restored), size_of(bounds), "{}", look_of(&window));
    let display = window.MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST);
    let room = display.GetMonitorInfo().unwrap().rcWork;
    assert!(room.left <= restored.left && room.top <= restored.top);
    assert!(restored.right <= room.right && restored.bottom <= room.bottom);
}

#[test]
fn a_window_that_is_asked_to_start_minimised_is_maximised_once_it_is_shown() {
    for (name, way) in [
        ("minimised", SHOW_MINIMIZED),
        ("minimised-behind", SHOW_MINIMIZED_WITHOUT_ACTIVATION),
    ] {
        let stage = maximised_by_a_start_that_asks(name, way);
        let window = first_seen(&stage);
        assert!(window.IsIconic(), "{name}: {}", look_of(&window));
        thread::sleep(TIME_IN_WHICH_A_WINDOW_WOULD_CHANGE);
        assert!(window.IsIconic(), "{name}: {}", look_of(&window));
        assert_eq!(sizes_told_while_visible(&stage), [], "{name}");

        window.ShowWindowAsync(co::SW::RESTORE).unwrap();

        assert!(
            wait_until(|| !is_minimised_or_has_no_inside_yet(&window)),
            "{name}: {}",
            look_of(&window)
        );
        assert_fills_the_room_beside_the_taskbar(&window);
    }
}

#[test]
fn an_open_window_keeps_its_size_and_its_place_at_a_later_opening() {
    for (name, fills_its_screen) in [("stays-open", false), ("stays-maximised", true)] {
        let stage = started_with(name, &[opening(fills_its_screen)]);
        let window = first_seen(&stage);
        stage.last_state(|state| state.is_visible);
        let before = look_of(&window);

        send(&stage, &opening(!fills_its_screen));
        thread::sleep(TIME_IN_WHICH_A_WINDOW_WOULD_CHANGE);

        assert_eq!(look_of(&window), before);
        assert_eq!(window.IsZoomed(), fills_its_screen, "{before}");
    }
}

#[test]
fn no_window_is_seen_before_the_app_has_read_the_configuration() {
    let read_at_once = started_with("read-at-once", &[opening(false)]);
    let size = size_of(first_seen(&read_at_once).GetWindowRect().unwrap());
    drop(read_at_once);

    let stage = started_with("read-after-a-second", &[]);
    thread::sleep(TIME_OF_THE_READING);
    assert_eq!(visible_windows_of(stage.hanji.id()).len(), 0);
    send(&stage, &opening(false));

    let window = first_seen(&stage);
    assert_eq!(size_of(window.GetWindowRect().unwrap()), size);
    let last_told = stage.last_state(|state| state.is_visible);
    assert_eq!(sizes_told_while_visible(&stage)[0], last_told.size);
}

#[test]
fn no_window_is_seen_when_the_app_ends_before_it_has_read_the_configuration() {
    let mut stage = started_with("ends-while-reading", &[]);
    assert!(wait_until(|| stage.folder.join("process").exists()));
    fs::write(stage.folder.join("end"), "").unwrap();

    let mut windows = 0;
    assert!(wait_until(|| {
        windows += visible_windows_of(stage.hanji.id()).len();
        stage.hanji.try_wait().unwrap().is_some()
    }));
    assert_eq!(windows, 0);
}
