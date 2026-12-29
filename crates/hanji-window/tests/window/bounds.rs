#![cfg(test)]

use hanji_window::bounds::{Bounds, FramedPicture};
use hanji_window::extent::Extent;

const WIDTH_OF_THE_FRAME: i32 = 16;
const HEIGHT_OF_THE_FRAME: i32 = 39;

fn bounds([left, top]: [i32; 2], [width, height]: [i32; 2]) -> Bounds {
    Bounds {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn extent(width: u16, height: u16) -> Extent {
    Extent { width, height }
}

fn framed(corner: [i32; 2], [width, height]: [u16; 2]) -> Bounds {
    let width = i32::from(width) + WIDTH_OF_THE_FRAME;
    let height = i32::from(height) + HEIGHT_OF_THE_FRAME;
    bounds(corner, [width, height])
}

fn window(corner: [i32; 2], picture: [u16; 2]) -> FramedPicture {
    let [width, height] = picture;
    FramedPicture {
        bounds: framed(corner, picture),
        picture: extent(width, height),
    }
}

fn lies_in(window: Bounds, room: Bounds) -> bool {
    room.left <= window.left
        && room.top <= window.top
        && window.right <= room.right
        && window.bottom <= room.bottom
}

#[test]
fn a_new_window_has_the_first_picture_in_its_frame_where_the_display_has_the_room() {
    let new = window([200, 100], [900, 500]);
    let at_100_percent = new.opened_in(bounds([0, 0], [2560, 1392]), 1.0);
    assert_eq!(at_100_percent, framed([200, 100], [1200, 800]));
    let at_150_percent = new.opened_in(bounds([0, 0], [3840, 2088]), 1.5);
    assert_eq!(at_150_percent, framed([200, 100], [1800, 1200]));
}

#[test]
fn a_new_window_is_no_larger_than_the_room_beside_the_taskbar() {
    let new = window([200, 100], [900, 500]);
    let room = bounds([0, 0], [1920, 1008]);
    let opened = new.opened_in(room, 1.5);
    assert!(lies_in(opened, room));
    assert_eq!([opened.width(), opened.height()], [1816, 1008]);
}

#[test]
fn a_new_window_is_moved_into_the_room_of_its_own_display() {
    let taskbar_on_the_left = bounds([1980, 40], [1860, 1040]);
    for corner in [[1920, 0], [3000, 700]] {
        let opened = window(corner, [900, 500]).opened_in(taskbar_on_the_left, 1.0);
        assert!(lies_in(opened, taskbar_on_the_left), "{corner:?}");
        assert_eq!([opened.width(), opened.height()], [1216, 839]);
    }
}

#[test]
fn a_window_that_is_put_back_keeps_its_corner_where_the_display_has_the_room() {
    let room = bounds([0, 0], [1920, 1032]);
    let in_the_middle = window([400, 300], [300, 200]);
    assert_eq!(
        in_the_middle.put_back_in(room, extent(480, 320)),
        framed([400, 300], [480, 320])
    );
    let at_the_far_edge = window([1604, 793], [300, 200]);
    let put_back = at_the_far_edge.put_back_in(room, extent(480, 320));
    assert_eq!([put_back.right, put_back.bottom], [1920, 1032]);
}

#[test]
fn a_window_at_another_scale_keeps_its_middle() {
    let room = bounds([0, 0], [3840, 2088]);
    let grown = window([1000, 600], [1000, 600]).on_the_same_middle(extent(1500, 900), room);
    assert_eq!(grown, framed([750, 450], [1500, 900]));
}

#[test]
fn a_window_that_shrinks_on_the_display_after_stays_for_the_most_part_on_it() {
    let edge_of_the_displays = 1920;
    let after = bounds([edge_of_the_displays, 0], [1920, 1032]);
    let more_than_half_over = window([1020, 100], [1800, 1200]);
    let shrunk = more_than_half_over.on_the_same_middle(extent(1200, 800), after);
    assert_eq!([shrunk.width(), shrunk.height()], [1216, 839]);
    assert!(shrunk.right - edge_of_the_displays > edge_of_the_displays - shrunk.left);
}

#[test]
fn a_window_that_grows_keeps_its_title_on_the_display() {
    let room = bounds([0, 0], [1920, 1032]);
    let grown = window([100, 60], [1200, 800]).on_the_same_middle(extent(1800, 1200), room);
    assert_eq!(grown, framed([0, 0], [1800, 1200]));
}
