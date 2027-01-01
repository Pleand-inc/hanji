#![cfg(test)]

use std::ops::Range;

use super::colors::ColorsOfTheWindow;
use super::picture::{Picture, Rgb};

const START_OF_THE_FIRST_TAB: usize = 56;
const FROM_ONE_TAB_TO_THE_NEXT: usize = 48;
const HEIGHT_OVER_THE_NAME_IN_A_ROW: usize = 3;
const MIDDLE_OF_A_ROW: usize = 23;
const PLACE_IN_THE_LIST: usize = 100;

const START_OF_THE_TERMINAL: usize = 240;
const MARGIN_OF_THE_TEXT: usize = 8;
const WIDTH_OF_A_CELL: usize = 8;
const HEIGHT_OF_A_CELL: usize = 17;
const MIDDLE_OF_A_CELL: usize = 8;
const UNDER_THE_LETTERS_OF_A_CELL: Range<usize> = 12..HEIGHT_OF_A_CELL;
const ROWS_BELOW_A_CELL: usize = 4;
const COLUMNS_THAT_TELL_ONE_ROW_FROM_ANOTHER: usize = 40;
const HEIGHT_THAT_A_NOTICE_REACHES_INTO: usize = 16;

pub type Point = (i32, i32);

#[derive(Clone)]
pub struct Cells {
    pub row: usize,
    pub columns: Range<usize>,
}

fn point(x: usize, y: usize) -> Point {
    (i32::try_from(x).unwrap(), i32::try_from(y).unwrap())
}

fn start_of(column: usize) -> usize {
    START_OF_THE_TERMINAL + MARGIN_OF_THE_TEXT + column * WIDTH_OF_A_CELL
}

pub fn point_on_the_tab(place: usize) -> Point {
    let start = START_OF_THE_FIRST_TAB + place * FROM_ONE_TAB_TO_THE_NEXT;
    point(PLACE_IN_THE_LIST, start + MIDDLE_OF_A_ROW)
}

pub fn color_of_the_tab(picture: &Picture, place: usize) -> Rgb {
    let start = START_OF_THE_FIRST_TAB + place * FROM_ONE_TAB_TO_THE_NEXT;
    picture.at(PLACE_IN_THE_LIST, start + HEIGHT_OVER_THE_NAME_IN_A_ROW)
}

pub fn is_the_shown_tab(picture: &Picture, place: usize) -> bool {
    ColorsOfTheWindow::of(picture)
        .is_some_and(|colors| color_of_the_tab(picture, place) == colors.shown_tab)
}

pub fn lowest_place_of_the_shown_tab(picture: &Picture) -> Option<usize> {
    let shown_tab = ColorsOfTheWindow::of(picture)?.shown_tab;
    (0..picture.height())
        .rev()
        .find(|y| picture.at(PLACE_IN_THE_LIST, *y) == shown_tab)
}

pub fn rows_of_text(picture: &Picture, rows: Range<usize>) -> Vec<Vec<Rgb>> {
    let columns = START_OF_THE_TERMINAL..start_of(COLUMNS_THAT_TELL_ONE_ROW_FROM_ANOTHER);
    let heights = rows.start * HEIGHT_OF_A_CELL..rows.end * HEIGHT_OF_A_CELL;
    picture.part(columns, heights)
}

pub fn shows_a_notice(picture: &Picture) -> bool {
    let colors = ColorsOfTheWindow::of(picture).unwrap();
    let middle = usize::midpoint(START_OF_THE_TERMINAL, picture.width());
    let height = picture.height();
    (height - HEIGHT_THAT_A_NOTICE_REACHES_INTO..height)
        .any(|y| picture.at(middle, y) != colors.terminal)
}

impl Cells {
    pub fn part(&self, columns: Range<usize>) -> Self {
        let first = self.columns.start;
        Self {
            row: self.row,
            columns: first + columns.start..first + columns.end,
        }
    }

    fn middle_of_the_row(&self) -> usize {
        self.row * HEIGHT_OF_A_CELL + MIDDLE_OF_A_CELL
    }

    pub fn left_of_the_first(&self) -> Point {
        point(start_of(self.columns.start) + 1, self.middle_of_the_row())
    }

    pub fn right_of_the_last(&self) -> Point {
        point(start_of(self.columns.end) - 2, self.middle_of_the_row())
    }

    pub fn places_on(&self, picture: &Picture, ground: Rgb) -> Vec<usize> {
        let first = self.columns.start;
        self.columns
            .clone()
            .filter(|column| picture.at(start_of(*column), self.row * HEIGHT_OF_A_CELL) == ground)
            .map(|column| column - first)
            .collect()
    }

    pub fn have_a_line_under_them(&self, picture: &Picture) -> bool {
        let Some(colors) = ColorsOfTheWindow::of(picture) else {
            return false;
        };
        let columns = start_of(self.columns.start)..start_of(self.columns.end);
        UNDER_THE_LETTERS_OF_A_CELL
            .map(|height| self.row * HEIGHT_OF_A_CELL + height)
            .any(|y| columns.clone().all(|x| picture.at(x, y) != colors.terminal))
    }

    pub fn letters_in(&self, picture: &Picture) -> Vec<Vec<Rgb>> {
        let columns = start_of(self.columns.start)..start_of(self.columns.end);
        let top = self.row * HEIGHT_OF_A_CELL;
        picture.part(columns, top..top + UNDER_THE_LETTERS_OF_A_CELL.start)
    }

    pub fn have_only_ground_below_them(&self, picture: &Picture) -> bool {
        let columns = start_of(self.columns.start)..start_of(self.columns.end);
        let rows = self.row + 1..self.row + 1 + ROWS_BELOW_A_CELL;
        let below = picture.part(
            columns,
            rows.start * HEIGHT_OF_A_CELL..rows.end * HEIGHT_OF_A_CELL,
        );
        ColorsOfTheWindow::of(picture).is_some_and(|colors| {
            below
                .iter()
                .flatten()
                .all(|color| *color == colors.terminal)
        })
    }
}
