#![cfg(test)]

use hanji_window::icon::{Failure, Picture, resource_file_of};
use hanji_window::pictures_of_an_icon::Dot;

use crate::resource_file::{Entry, entries_of};

const SIDE_OF_THE_PICTURE: u32 = 1_024;
const SIDES: [usize; 10] = [16, 20, 24, 30, 32, 36, 40, 48, 64, 256];
const KIND_OF_A_PICTURE: u16 = 3;
const KIND_OF_AN_ICON: u16 = 14;
const BYTES_OF_THE_HEAD: usize = 40;

const RED: Dot = [255, 0, 0, 255];
const GREEN: Dot = [0, 255, 0, 255];
const BLACK: Dot = [0, 0, 0, 255];
const WHITE: Dot = [255; 4];

type Place = (usize, usize);

pub struct Held {
    side: usize,
    pub dots: Vec<Dot>,
}

const fn gray(value: u8) -> Dot {
    [value, value, value, 255]
}

fn entries_for(color_at: impl Fn((u32, u32)) -> Dot) -> Vec<Entry> {
    let rows = 0..SIDE_OF_THE_PICTURE;
    let places = rows.flat_map(|down| (0..SIDE_OF_THE_PICTURE).map(move |across| (across, down)));
    let dots = places.map(color_at).collect();
    let size = (SIDE_OF_THE_PICTURE, SIDE_OF_THE_PICTURE);
    let picture = Picture::of(size, dots).unwrap();
    entries_of(&resource_file_of(&picture).unwrap())
}

pub fn held_in(data: &[u8]) -> Held {
    let long_at = |place: usize| {
        let bytes = data[place..place + 4].try_into().unwrap();
        usize::try_from(u32::from_le_bytes(bytes)).unwrap()
    };
    let side = long_at(4);
    assert_eq!(long_at(0), BYTES_OF_THE_HEAD);
    assert_eq!(long_at(8), side * 2);
    assert_eq!(data[12..16], [1, 0, 32, 0]);
    let (dots, mask) = data[BYTES_OF_THE_HEAD..].split_at(side * side * 4);
    assert_eq!(mask, vec![0; side * side.div_ceil(32) * 4]);
    let (dots, _) = dots.as_chunks::<4>();
    let from_the_top = dots.chunks(side).rev().flatten();
    Held {
        side,
        dots: from_the_top
            .map(|[blue, green, red, cover]| [*red, *green, *blue, *cover])
            .collect(),
    }
}

fn pictures_for(color_at: impl Fn((u32, u32)) -> Dot) -> Vec<Held> {
    let entries = entries_for(color_at).into_iter();
    let pictures = entries.filter(|entry| entry.kind == KIND_OF_A_PICTURE);
    pictures.map(|entry| held_in(&entry.data)).collect()
}

fn assert_that_each_dot_is(picture: &Held, expected: impl Fn(Place) -> Dot) {
    let side = picture.side;
    for (place, dot) in picture.dots.iter().enumerate() {
        let place = (place % side, place / side);
        assert_eq!(*dot, expected(place), "{place:?} at {side}");
    }
}

pub fn with_the_side(pictures: &[Held], side: usize) -> &Held {
    let mut pictures = pictures.iter();
    pictures.find(|picture| picture.side == side).unwrap()
}

#[test]
fn each_of_the_ten_pictures_has_the_colors_of_the_whole_one_at_their_places() {
    let half = SIDE_OF_THE_PICTURE / 2;
    let pictures = pictures_for(|(across, down)| {
        if across < half && down < half {
            RED
        } else {
            GREEN
        }
    });
    let sides: Vec<usize> = pictures.iter().map(|picture| picture.side).collect();
    assert_eq!(sides, SIDES);
    for picture in &pictures {
        let half = picture.side / 2;
        assert_that_each_dot_is(picture, |(across, down)| {
            if across < half && down < half {
                RED
            } else {
                GREEN
            }
        });
    }
}

#[test]
fn the_one_icon_names_each_picture_with_its_side_and_its_length() {
    let entries = entries_for(|_| BLACK);
    let [_, pictures @ .., icon] = entries.as_slice() else {
        panic!("the file has {} entries", entries.len());
    };
    assert_eq!((icon.kind, icon.number), (KIND_OF_AN_ICON, 1));
    let mut expected = vec![0, 0, 1, 0, 10, 0];
    for (picture, side) in pictures.iter().zip(SIDES) {
        assert_eq!(picture.kind, KIND_OF_A_PICTURE);
        let side = u8::try_from(side).unwrap_or(0);
        expected.extend([side, side, 0, 0, 1, 0, 32, 0]);
        let length = u32::try_from(picture.data.len()).unwrap();
        expected.extend(length.to_le_bytes());
        expected.extend(picture.number.to_le_bytes());
    }
    assert_eq!(pictures.len(), SIDES.len());
    assert_eq!(icon.data, expected);
}

#[test]
fn a_picture_with_fewer_dots_than_its_size_says_is_refused() {
    let size = (SIDE_OF_THE_PICTURE, SIDE_OF_THE_PICTURE);
    let refused = Picture::of(size, vec![BLACK; 3]).err();
    assert_eq!(refused, Some(Failure::AnotherCountOfDots(3)));
}

#[test]
fn a_dot_over_two_colors_has_their_mean_by_the_part_that_each_covers() {
    let pictures = pictures_for(|(across, _)| if across < 48 { BLACK } else { WHITE });
    assert_that_each_dot_is(with_the_side(&pictures, 16), |(across, _)| {
        if across == 0 { gray(64) } else { WHITE }
    });
}

#[test]
fn a_column_that_two_dots_share_counts_for_each_by_its_part() {
    let pictures = pictures_for(|(across, _)| if across == 25 { WHITE } else { BLACK });
    assert_that_each_dot_is(with_the_side(&pictures, 40), |(across, _)| match across {
        0 => gray(6),
        1 => gray(4),
        _ => BLACK,
    });
}

#[test]
fn a_row_that_two_dots_share_counts_for_each_by_its_part() {
    let pictures = pictures_for(|(_, down)| if down == 25 { WHITE } else { BLACK });
    assert_that_each_dot_is(with_the_side(&pictures, 40), |(_, down)| match down {
        0 => gray(6),
        1 => gray(4),
        _ => BLACK,
    });
}

#[test]
fn a_value_is_rounded_down_below_a_half_and_up_above_it() {
    let pictures = pictures_for(|place| if place == (0, 0) { WHITE } else { BLACK });
    assert_that_each_dot_is(with_the_side(&pictures, 16), |_| BLACK);
    assert_that_each_dot_is(with_the_side(&pictures, 256), |place| {
        if place == (0, 0) { gray(16) } else { BLACK }
    });
}
