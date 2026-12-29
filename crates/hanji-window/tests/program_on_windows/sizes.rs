#![cfg(test)]

use hanji_configuration::pipe::order::{FontOrder, Order};
use hanji_configuration::pipe::told::{Metrics, Told};
use hanji_window::extent::Extent;
use winsafe::{HWND, POINT, SIZE, co};

use super::orders::send;
use super::stage::Stage;
use super::told_scale::tell_a_scale_of_150_percent;
use super::windows_of_a_process::visible_windows_of;

const FONTS: u32 = 7;

fn window_of(stage: &Stage) -> HWND {
    visible_windows_of(stage.hanji.id()).pop().unwrap()
}

fn picture_in(window: &HWND) -> Extent {
    let picture = window.GetClientRect().unwrap();
    let [width, height] = [picture.right, picture.bottom].map(|end| u16::try_from(end).unwrap());
    Extent { width, height }
}

fn metrics_in(told: &Told) -> Option<&Metrics> {
    if let Told::Metrics(metrics) = told {
        Some(metrics)
    } else {
        None
    }
}

fn is_a_state_at(told: &Told, scale: f32) -> bool {
    matches!(told, Told::Window(state) if state.scale.to_bits() == scale.to_bits())
}

#[test]
fn the_window_opens_beside_the_taskbar_with_no_more_than_the_first_picture() {
    let stage = Stage::open("first-size");
    let told = stage.last_state(|state| state.is_visible);
    let window = window_of(&stage);
    let display = window.MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST);
    let room = display.GetMonitorInfo().unwrap().rcWork;
    let bounds = window.GetWindowRect().unwrap();
    assert!(room.left <= bounds.left && room.top <= bounds.top);
    assert!(bounds.right <= room.right && bounds.bottom <= room.bottom);

    let picture = picture_in(&window);
    assert_eq!(told.scale, 1.0);
    assert_eq!(told.size, picture.in_points(1.0));
    let first = Extent::of_the_first_picture(1.0);
    let fills_the_width = bounds.right - bounds.left == room.right - room.left;
    let fills_the_height = bounds.bottom - bounds.top == room.bottom - room.top;
    assert!(picture.width == first.width || fills_the_width);
    assert!(picture.height == first.height || fills_the_height);
}

#[test]
fn a_window_that_is_told_another_scale_keeps_its_points_and_tells_the_scale_before_the_measures() {
    let stage = Stage::open("another-scale");
    stage.last_state(|state| state.is_visible);
    let window = window_of(&stage);
    let size = SIZE { cx: 400, cy: 300 };
    let corner = POINT { x: 200, y: 150 };
    window.MoveWindow(corner, size, true).unwrap();
    let before = picture_in(&window);
    stage.last_state(|state| state.size == before.in_points(1.0));
    let fonts = Order::UseFonts(FontOrder {
        number: FONTS,
        size: 14.0,
        families: Vec::new(),
    });
    send(&stage, &fonts);
    let metrics = stage.last_told(|told| metrics_in(&told).cloned());

    let scaled = tell_a_scale_of_150_percent(&stage);
    let after = Extent::of_the_points(before.in_points(1.0), 1.5);
    assert_eq!(picture_in(&window), after);
    assert_eq!(scaled.size, after.in_points(1.5));

    let metrics_again = stage.last_told(|told| {
        metrics_in(&told)
            .filter(|again| **again != metrics)
            .cloned()
    });
    assert_eq!(metrics_again.number, FONTS);
    let cell = Extent {
        width: metrics_again.width_in_pixels,
        height: metrics_again.height_in_pixels,
    };
    assert_eq!(metrics_again.cell, cell.in_points(1.5));
    let told = stage.told();
    let measures = Told::Metrics(metrics_again);
    let first_state_at_the_scale = told
        .iter()
        .position(|told| is_a_state_at(told, scaled.scale))
        .unwrap();
    let place_of_the_measures = told.iter().position(|told| *told == measures).unwrap();
    assert!(first_state_at_the_scale < place_of_the_measures, "{told:?}");
}
