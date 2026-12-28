#![cfg(test)]

use std::collections::BTreeSet;

use hanji_window::disc::{Dot, SIDES, description_of, icon_file_of, picture_of};

const RED: [u8; 3] = [0xC4, 0x2B, 0x1C];
const WHITE: Dot = [255; 4];
const NOTHING: Dot = [0; 4];
const DIGITS: [[&str; 5]; 9] = [
    [".#.", "##.", ".#.", ".#.", "###"],
    ["###", "..#", "###", "#..", "###"],
    ["###", "..#", "###", "..#", "###"],
    ["#.#", "#.#", "###", "..#", "..#"],
    ["###", "#..", "###", "..#", "###"],
    ["###", "#..", "###", "#.#", "###"],
    ["###", "..#", "..#", "..#", "..#"],
    ["###", "#.#", "###", "#.#", "###"],
    ["###", "#.#", "###", "..#", "###"],
];
const PLUS: [&str; 3] = [".#.", "###", ".#."];

type Place = (usize, usize);

fn pixels_of(rows: &[&str], (left, top): Place, side_of_a_dot: usize) -> BTreeSet<Place> {
    let dots = rows.iter().enumerate().flat_map(|(row, dots)| {
        let across = dots.chars().enumerate();
        across.filter_map(move |(column, dot)| (dot == '#').then_some((column, row)))
    });
    let within = move |from: usize| from..from + side_of_a_dot;
    dots.flat_map(|(column, row)| {
        let rows = within(top + row * side_of_a_dot);
        rows.flat_map(move |down| {
            within(left + column * side_of_a_dot).map(move |across| (across, down))
        })
    })
    .collect()
}

fn white_of(picture: &[Dot], side: u8) -> BTreeSet<Place> {
    let side = usize::from(side);
    let places = picture.iter().enumerate();
    places
        .filter_map(|(place, dot)| (*dot == WHITE).then_some((place % side, place / side)))
        .collect()
}

fn is_a_circle_under_the_white(picture: &[Dot], side: u8) -> bool {
    let half = f64::from(side) / 2.0;
    picture.iter().enumerate().all(|(place, dot)| {
        let side = usize::from(side);
        let [across, down] = [place % side, place / side]
            .map(|pixel| f64::from(u8::try_from(pixel).unwrap()) + 0.5 - half);
        let from_the_middle = across.hypot(down);
        let [red, green, blue, cover] = *dot;
        let is_of_the_three = *dot == WHITE || *dot == NOTHING || [red, green, blue] == RED;
        let is_whole = *dot == WHITE || cover == 255;
        is_of_the_three
            && (from_the_middle > half - 1.0 || is_whole)
            && (from_the_middle < half + 1.0 || *dot == NOTHING)
            && (*dot != WHITE || from_the_middle < half - 1.0)
    })
}

#[test]
fn the_disc_of_each_count_up_to_nine_holds_its_digit_in_white_on_a_red_circle() {
    for (side, unit) in SIDES.into_iter().zip([1, 2]) {
        for (count, digit) in (1..).zip(DIGITS) {
            let picture = picture_of(count, side);
            assert_eq!(picture.len(), usize::from(side).pow(2));
            assert_eq!(
                white_of(&picture, side),
                pixels_of(&digit, (5 * unit, 3 * unit), 2 * unit),
                "{count} at {side}"
            );
            assert!(is_a_circle_under_the_white(&picture, side));
        }
    }
}

#[test]
fn each_count_above_nine_has_the_one_disc_with_nine_and_a_plus() {
    let [.., nine] = DIGITS;
    for (side, unit) in SIDES.into_iter().zip([1, 2]) {
        let picture = picture_of(10, side);
        let mut white = pixels_of(&nine, (3 * unit, 3 * unit), 2 * unit);
        white.extend(pixels_of(&PLUS, (10 * unit, 3 * unit), unit));
        assert_eq!(white_of(&picture, side), white);
        assert!(is_a_circle_under_the_white(&picture, side));
        assert_eq!(picture_of(12, side), picture);
        assert_eq!(picture_of(u32::MAX, side), picture);
        assert_ne!(picture_of(9, side), picture);
    }
}

#[test]
fn the_edge_of_the_circle_is_in_part_transparent() {
    let picture = picture_of(1, 16);
    let covers: BTreeSet<u8> = picture.iter().map(|[.., cover]| *cover).collect();
    assert!(covers.contains(&0));
    assert!(covers.contains(&255));
    assert!(covers.iter().any(|cover| (1..255).contains(cover)));
    let [corner, ..] = picture.as_slice() else {
        panic!("the picture is empty");
    };
    assert_eq!(*corner, NOTHING);
}

fn number_at(file: &[u8], place: usize) -> usize {
    let bytes = file.get(place..place + 4).unwrap();
    usize::try_from(u32::from_le_bytes(bytes.try_into().unwrap())).unwrap()
}

fn picture_in(file: &[u8], entry: usize, side: u8) -> Vec<Dot> {
    let start_of_the_entry = 6 + 16 * entry;
    let length = number_at(file, start_of_the_entry + 8);
    let place = number_at(file, start_of_the_entry + 12);
    let width = usize::from(side);
    assert_eq!(
        file.get(start_of_the_entry..start_of_the_entry + 8)
            .unwrap(),
        [side, side, 0, 0, 1, 0, 32, 0]
    );
    assert_eq!(length, 40 + width * width * 4 + width * 4);
    assert_eq!(number_at(file, place), 40);
    assert_eq!(number_at(file, place + 4), width);
    assert_eq!(number_at(file, place + 8), width * 2);
    assert_eq!(file.get(place + 12..place + 16).unwrap(), [1, 0, 32, 0]);
    let dots = file
        .get(place + 40..place + 40 + width * width * 4)
        .unwrap();
    let rows_from_the_bottom = dots.chunks(width * 4);
    rows_from_the_bottom
        .rev()
        .flat_map(|row| row.chunks(4))
        .map(|dot| {
            let [blue, green, red, cover] = dot.try_into().unwrap();
            [red, green, blue, cover]
        })
        .collect()
}

#[test]
fn the_file_of_a_disc_names_its_two_pictures_and_holds_each_as_it_was_drawn() {
    let file = icon_file_of(3);
    assert_eq!(file.get(..6).unwrap(), [0, 0, 1, 0, 2, 0]);
    assert_eq!(number_at(&file, 6 + 12), 6 + 16 * 2);
    assert_eq!(
        number_at(&file, 6 + 16 + 12),
        6 + 16 * 2 + number_at(&file, 6 + 8)
    );
    assert_eq!(
        file.len(),
        number_at(&file, 6 + 16 + 12) + number_at(&file, 6 + 16 + 8)
    );
    for (entry, side) in SIDES.into_iter().enumerate() {
        assert_eq!(picture_in(&file, entry, side), picture_of(3, side));
    }
}

#[test]
fn the_mask_of_a_picture_marks_the_dots_without_a_cover() {
    let file = icon_file_of(3);
    let place_of_the_mask = number_at(&file, 6 + 12) + 40 + 16 * 16 * 4;
    let rows: Vec<&[u8]> = file
        .get(place_of_the_mask..place_of_the_mask + 16 * 4)
        .unwrap()
        .chunks(4)
        .collect();
    let picture = picture_of(3, 16);
    for (row, dots) in rows.into_iter().rev().zip(picture.chunks(16)) {
        let marked: Vec<bool> = row
            .iter()
            .flat_map(|byte| (0..8).rev().map(move |bit| (byte >> bit) & 1 == 1))
            .take(16)
            .collect();
        let without_a_cover: Vec<bool> = dots.iter().map(|[.., cover]| *cover == 0).collect();
        assert_eq!(marked, without_a_cover);
        assert_eq!(row.get(2..).unwrap(), [0, 0]);
    }
}

#[test]
fn the_description_of_a_disc_says_the_count() {
    assert_eq!(description_of(1), "알림 1개");
    assert_eq!(description_of(12), "알림 12개");
}
