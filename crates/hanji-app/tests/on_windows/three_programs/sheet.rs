#![cfg(test)]

use std::ops::Range;

use super::picture::{Picture, Rgb};

const LEAST_OF_EACH_COLOR_OF_THE_SHEET: u8 = 200;
const RED_OVER_BLUE_ON_THE_SHEET: Range<u8> = 8..25;
const MOST_OF_EACH_COLOR_OF_THE_SIGN: u8 = 100;
const FEWEST_DOTS_OF_THE_SHEET_IN_A_LINE: usize = 8;
const LEAST_PERCENT_OF_THE_SHEET: usize = 75;
const LEAST_PERCENT_OF_THE_SIGN: usize = 3;

pub fn is_of_the_sheet(Rgb(red, green, blue): Rgb) -> bool {
    red.min(green).min(blue) >= LEAST_OF_EACH_COLOR_OF_THE_SHEET
        && RED_OVER_BLUE_ON_THE_SHEET.contains(&red.saturating_sub(blue))
}

fn is_of_the_sign(Rgb(red, green, blue): Rgb) -> bool {
    red.max(green).max(blue) < MOST_OF_EACH_COLOR_OF_THE_SIGN
}

fn count(dots: &[Rgb], is_counted: fn(Rgb) -> bool) -> usize {
    dots.iter().filter(|dot| is_counted(**dot)).count()
}

fn span_of_the_sheet(
    lines: Range<usize>,
    dots_of: impl Fn(usize) -> Vec<Rgb>,
) -> Option<Range<usize>> {
    let mut held = lines.filter(|line| {
        count(&dots_of(*line), is_of_the_sheet) >= FEWEST_DOTS_OF_THE_SHEET_IN_A_LINE
    });
    let first = held.next()?;
    let last = held.next_back().unwrap_or(first);
    Some(first..last + 1)
}

pub fn holds_the_sheet_nowhere(picture: &Picture) -> bool {
    picture.count(is_of_the_sheet) < FEWEST_DOTS_OF_THE_SHEET_IN_A_LINE
}

pub fn side_of_the_icon_in(picture: &Picture) -> Option<usize> {
    let (width, height) = (picture.width(), picture.height());
    let columns = span_of_the_sheet(0..width, |x| {
        (0..height).map(|y| picture.at(x, y)).collect()
    })?;
    let rows = span_of_the_sheet(0..height, |y| {
        (0..width).map(|x| picture.at(x, y)).collect()
    })?;
    let side = columns.len();
    let is_a_square = side == rows.len();
    let dots = picture.part(columns, rows).concat();
    let has_the_percent =
        |least: usize, is_counted| count(&dots, is_counted) * 100 >= dots.len() * least;
    let has_the_sheet = has_the_percent(LEAST_PERCENT_OF_THE_SHEET, is_of_the_sheet);
    let has_the_sign = has_the_percent(LEAST_PERCENT_OF_THE_SIGN, is_of_the_sign);
    (is_a_square && has_the_sheet && has_the_sign).then_some(side)
}
