#![cfg(test)]

use hanji_window::wheel::{Notch, rows_that_fit};

const NOTCH: i16 = 120;

#[test]
fn a_notch_is_the_lines_that_windows_scrolls_one_way_and_the_other() {
    let lines = [3, 5].map(|lines| {
        let notch = Notch::Lines(lines);
        [NOTCH, -NOTCH].map(|turn| notch.lines_of(turn, 40))
    });
    assert_eq!(lines, [[3.0, -3.0], [5.0, -5.0]]);
}

#[test]
fn several_notches_and_a_part_of_a_notch_are_as_many_times_the_lines() {
    let turns = [3 * NOTCH, NOTCH / 2, NOTCH / 3];
    assert_eq!(
        turns.map(|turn| Notch::Lines(3).lines_of(turn, 40)),
        [9.0, 1.5, 1.0]
    );
}

#[test]
fn a_notch_of_a_screen_is_the_whole_rows_that_fit_the_picture() {
    let rows = rows_that_fit(819, 20);
    assert_eq!(rows, 40);
    assert_eq!(Notch::Screen.lines_of(NOTCH, rows), 40.0);
}

#[test]
fn no_row_fits_before_the_fonts_are_known() {
    assert_eq!(rows_that_fit(819, 0), 0);
}

#[test]
fn the_setting_of_windows_names_lines_or_a_screen() {
    let settings = ["3", "0", "-1", "4294967295"].map(Notch::read);
    assert_eq!(
        settings,
        [
            Some(Notch::Lines(3)),
            Some(Notch::Lines(0)),
            Some(Notch::Screen),
            Some(Notch::Screen),
        ]
    );
    assert_eq!(["", "many", "-2", "70000"].map(Notch::read), [None; 4]);
}

#[test]
fn without_a_setting_a_notch_is_three_lines() {
    assert_eq!(Notch::default(), Notch::Lines(3));
}
