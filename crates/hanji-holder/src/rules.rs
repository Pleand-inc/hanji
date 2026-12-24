pub const MOST_WAITING_INPUT: usize = 4 * 1_024 * 1_024;

#[must_use]
pub fn input_fits(waiting: usize, more: usize) -> bool {
    waiting <= MOST_WAITING_INPUT && more <= MOST_WAITING_INPUT - waiting
}

#[must_use]
pub fn is_a_place(place_from_1: usize, tabs: usize) -> bool {
    place_from_1 != 0 && place_from_1 <= tabs
}

#[cfg(test)]
mod tests {
    use super::{MOST_WAITING_INPUT, input_fits};

    #[test]
    fn input_fits_up_to_its_bound() {
        assert!(input_fits(0, MOST_WAITING_INPUT));
        assert!(input_fits(MOST_WAITING_INPUT, 0));
        assert!(!input_fits(MOST_WAITING_INPUT, 1));
        assert!(!input_fits(MOST_WAITING_INPUT + 1, 0));
        assert!(!input_fits(1, usize::MAX));
    }
}
