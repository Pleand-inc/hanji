#![cfg(test)]

use std::num::NonZeroU16;

use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_window::extent::Extent;
use hanji_window::scale::{
    area_on_whole_pixels, point_on_a_whole_pixel, scale_of, whole_pixels_in, whole_pixels_of,
};

fn extent(width: u16, height: u16) -> Extent {
    Extent { width, height }
}

fn size(width: f32, height: f32) -> Size {
    Size { width, height }
}

#[test]
fn a_scale_is_the_dots_of_an_inch_by_96() {
    let scales = [96, 120, 144, 192].map(|dots| scale_of(NonZeroU16::new(dots).unwrap()));
    assert_eq!(scales, [1.0, 1.25, 1.5, 2.0]);
}

#[test]
fn the_pixels_of_a_picture_by_the_scale_are_its_points() {
    assert_eq!(extent(1000, 600).in_points(1.0), size(1000.0, 600.0));
    assert_eq!(extent(1500, 900).in_points(1.5), size(1000.0, 600.0));
}

#[test]
fn the_points_of_a_picture_give_its_pixels_again() {
    for scale in [1.0, 1.25, 1.5, 1.75, 2.25] {
        let picture = extent(1001, 603);
        assert_eq!(
            Extent::of_the_points(picture.in_points(scale), scale),
            picture
        );
    }
}

#[test]
fn the_first_picture_has_1200_by_800_points() {
    let first = [1.0, 1.5].map(Extent::of_the_first_picture);
    assert_eq!(first, [extent(1200, 800), extent(1800, 1200)]);
}

#[test]
fn a_picture_under_480_by_320_points_is_put_back_in_the_length_that_is_too_small() {
    let cases = [
        (extent(300, 200), Some(extent(480, 320))),
        (extent(300, 600), Some(extent(480, 600))),
        (extent(600, 200), Some(extent(600, 320))),
        (extent(480, 320), None),
    ];
    for (picture, put_back) in cases {
        assert_eq!(picture.to_put_back(1.0), put_back, "{picture:?}");
    }
    assert_eq!(extent(719, 480).to_put_back(1.5), Some(extent(720, 480)));
    assert_eq!(extent(720, 480).to_put_back(1.5), None);
}

#[test]
fn a_place_in_points_is_drawn_on_the_whole_pixel_of_its_scale() {
    let point = Point { x: 100.0, y: 33.0 };
    let drawn = Point { x: 150.0, y: 50.0 };
    assert_eq!(point_on_a_whole_pixel(point, 1.5), drawn);
}

#[test]
fn two_areas_that_touch_in_points_touch_in_pixels() {
    let area = Area {
        x: 1.0,
        y: 3.0,
        width: 10.0,
        height: 5.0,
    };
    let beside = Area { x: 11.0, ..area };
    let [first, second] = [area, beside].map(|area| area_on_whole_pixels(area, 1.25));
    let expected = Area {
        x: 1.0,
        y: 4.0,
        width: 13.0,
        height: 6.0,
    };
    assert_eq!(first, expected);
    assert_eq!(second.x, first.x + first.width);
}

#[test]
fn a_length_is_at_least_one_whole_pixel() {
    let lengths = [(2.0, 1.0), (2.0, 1.25), (0.4, 1.0)];
    let pixels = lengths.map(|(length, scale)| whole_pixels_of(length, scale));
    assert_eq!(pixels, [2.0, 3.0, 1.0]);
}

#[test]
fn the_whole_pixels_in_a_length_leave_out_a_part_of_one_and_are_at_least_one() {
    let lengths = [(1.0, 1.0), (1.0, 1.5), (1.0, 2.0), (1.0, 2.5), (0.4, 1.0)];
    let pixels = lengths.map(|(length, scale)| whole_pixels_in(length, scale));
    assert_eq!(pixels, [1.0, 1.0, 2.0, 2.0, 1.0]);
}
