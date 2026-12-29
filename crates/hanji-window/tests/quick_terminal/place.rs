#![cfg(test)]

use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge};
use hanji_window::bounds::Bounds;
use hanji_window::cell::Cell;
use hanji_window::quick_terminal::place::bounds_of;

const ROOM: Bounds = Bounds {
    left: 100,
    top: 50,
    right: 1700,
    bottom: 1050,
};
const CELL_OF_14_POINTS: Cell = Cell {
    width: 8,
    height: 17,
    baseline: 13,
};
const CELL_OF_40_POINTS: Cell = Cell {
    width: 24,
    height: 47,
    baseline: 37,
};
const CELL_OF_72_POINTS: Cell = Cell {
    width: 43,
    height: 84,
    baseline: 66,
};

fn place((edge, percent): (Edge, f32), room: Bounds, cell: Cell) -> Bounds {
    bounds_of(PlaceAtAnEdge { edge, percent }, (room, cell)).unwrap()
}

#[test]
fn at_the_top_it_is_as_wide_as_the_free_room_and_takes_the_share_of_the_height() {
    let expected = Bounds {
        bottom: 450,
        ..ROOM
    };
    assert_eq!(place((Edge::Top, 40.0), ROOM, CELL_OF_14_POINTS), expected);
}

#[test]
fn at_each_other_edge_it_is_as_long_as_that_edge_and_takes_the_share_of_the_other_side() {
    let places = [
        (Edge::Bottom, Bounds { top: 750, ..ROOM }),
        (Edge::Left, Bounds { right: 580, ..ROOM }),
        (Edge::Right, Bounds { left: 1220, ..ROOM }),
    ];
    for (edge, expected) in places {
        assert_eq!(place((edge, 30.0), ROOM, CELL_OF_14_POINTS), expected);
    }
}

#[test]
fn a_share_that_is_no_whole_pixel_is_rounded_down() {
    let at_two_pixels_a_point = Bounds {
        left: 0,
        top: 0,
        right: 3200,
        bottom: 2004,
    };
    let placed = place((Edge::Top, 40.0), at_two_pixels_a_point, CELL_OF_14_POINTS);
    assert_eq!(placed.height(), 801);
}

#[test]
fn it_touches_a_taskbar_at_its_edge_and_does_not_lie_under_it() {
    let above_the_taskbar = Bounds {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1032,
    };
    let at_the_bottom = place((Edge::Bottom, 40.0), above_the_taskbar, CELL_OF_14_POINTS);
    assert_eq!((at_the_bottom.top, at_the_bottom.bottom), (620, 1032));

    let under_the_taskbar = Bounds {
        top: 48,
        bottom: 1080,
        ..above_the_taskbar
    };
    let at_the_top = place((Edge::Top, 40.0), under_the_taskbar, CELL_OF_14_POINTS);
    assert_eq!((at_the_top.top, at_the_top.bottom), (48, 460));
}

#[test]
fn a_share_with_less_than_5_rows_takes_the_room_of_5_rows() {
    let placed = place((Edge::Top, 10.0), ROOM, CELL_OF_40_POINTS);
    assert_eq!(placed.height(), 5 * 47);
}

#[test]
fn a_share_with_less_than_20_columns_takes_the_room_of_20_columns() {
    let placed = place((Edge::Left, 10.0), ROOM, CELL_OF_40_POINTS);
    assert_eq!(placed.width(), 20 * 24);
}

#[test]
fn it_takes_no_more_than_the_free_room() {
    let low = Bounds {
        bottom: ROOM.top + 300,
        ..ROOM
    };
    assert_eq!(place((Edge::Top, 10.0), low, CELL_OF_72_POINTS), low);
}

#[test]
fn a_display_beside_the_first_one_has_places_left_of_and_above_zero() {
    let beside = Bounds {
        left: -1600,
        top: -200,
        right: 0,
        bottom: 800,
    };
    let expected = Bounds {
        bottom: 200,
        ..beside
    };
    assert_eq!(
        place((Edge::Top, 40.0), beside, CELL_OF_14_POINTS),
        expected
    );
}
