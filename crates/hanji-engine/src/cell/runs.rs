use super::{BITS_OF_ASCII, BITS_OF_THE_KIND, BITS_OF_THE_LOOK, Cell, SECOND_OF_TWO};
use crate::look_table::LookNumber;

pub const CELLS_OF_A_STEP: usize = 16;

fn bits_in_any_of(cells: &[Cell]) -> u64 {
    cells.iter().fold(0, |bits, cell| bits | cell.0)
}

pub fn is_blank(cells: &[Cell]) -> bool {
    bits_in_any_of(cells) == 0
}

pub fn is_empty(cells: &[Cell]) -> bool {
    bits_in_any_of(cells) & BITS_OF_THE_KIND == 0
}

pub fn has_a_look(cells: &[Cell]) -> bool {
    bits_in_any_of(cells) & BITS_OF_THE_LOOK != 0
}

pub fn sum_of_the_further_points(cells: &[Cell]) -> usize {
    cells
        .iter()
        .map(|cell| usize::from(cell.further_points()))
        .sum()
}

pub fn place_of_a_second_half(cells: &[Cell]) -> Option<usize> {
    place_of_the_first(cells, |cell| cell.0 & SECOND_OF_TWO)
}

pub fn count_of_letters_in(cells: &[Cell], look: LookNumber) -> usize {
    let without_its_letter = Cell::of_one('\0', look).0;
    place_of_the_first(cells, |cell| (cell.0 ^ without_its_letter) & !BITS_OF_ASCII)
        .unwrap_or(cells.len())
}

fn place_of_the_first(cells: &[Cell], bits_of: impl Fn(Cell) -> u64) -> Option<usize> {
    if cells.first().is_some_and(|first| bits_of(*first) != 0) {
        return Some(0);
    }
    let mut passed = 0;
    for step in cells.chunks(CELLS_OF_A_STEP) {
        if step.iter().fold(0, |bits, cell| bits | bits_of(*cell)) != 0 {
            return step
                .iter()
                .position(|cell| bits_of(*cell) != 0)
                .map(|place| passed + place);
        }
        passed += step.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{CELLS_OF_A_STEP, count_of_letters_in, place_of_a_second_half};
    use crate::cell::Cell;
    use crate::look_table::LookNumber;

    const LOOK: LookNumber = LookNumber::DEFAULT;

    fn letters_with(place: usize, cell: Cell) -> Vec<Cell> {
        let mut cells = vec![Cell::of_one('~', LOOK); 2 * CELLS_OF_A_STEP + 1];
        cells[place] = cell;
        cells
    }

    #[test]
    fn letters_are_counted_up_to_the_first_cell_that_is_none() {
        let mut with_a_mark = Cell::of_one('e', LOOK);
        with_a_mark.take_further_points(1);
        for place in 0..=2 * CELLS_OF_A_STEP {
            for other in [
                Cell::empty(LOOK),
                Cell::of_one('é', LOOK),
                Cell::of_one('a', LookNumber::of(1)),
                Cell::first_of_two('한', LOOK),
                Cell::second_of_two(LOOK),
                with_a_mark,
            ] {
                assert_eq!(
                    count_of_letters_in(&letters_with(place, other), LOOK),
                    place
                );
            }
        }
        let letters = letters_with(0, Cell::of_one(' ', LOOK));
        assert_eq!(count_of_letters_in(&letters, LOOK), letters.len());
        assert_eq!(count_of_letters_in(&letters, LookNumber::of(1)), 0);
    }

    #[test]
    fn the_first_second_half_is_found_in_each_place() {
        for place in 0..=2 * CELLS_OF_A_STEP {
            let mut cells = letters_with(place, Cell::second_of_two(LOOK));
            cells[2 * CELLS_OF_A_STEP] = Cell::second_of_two(LOOK);
            assert_eq!(place_of_a_second_half(&cells), Some(place));
        }
        let cells = letters_with(3, Cell::first_of_two('한', LOOK));
        assert_eq!(place_of_a_second_half(&cells), None);
    }
}
