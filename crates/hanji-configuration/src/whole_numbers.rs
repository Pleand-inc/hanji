#[must_use]
pub fn whole_part_of(number: f32) -> u16 {
    let mut whole = 0;
    for bit in (0..u16::BITS).rev() {
        let higher = whole | (1 << bit);
        if f32::from(higher) <= number {
            whole = higher;
        }
    }
    whole
}

#[must_use]
pub fn nearest_whole(number: f32) -> u16 {
    whole_part_of(number + 0.5)
}

#[cfg(test)]
mod tests {
    use super::{nearest_whole, whole_part_of};

    #[test]
    fn the_whole_part_leaves_out_what_follows_the_point() {
        let numbers = [0.0, 0.99, 1.0, 141.17, 65_535.0];
        assert_eq!(numbers.map(whole_part_of), [0, 0, 1, 141, 65_535]);
    }

    #[test]
    fn a_number_outside_the_range_gives_the_nearest_end() {
        let numbers = [-3.0, 70_000.0, f32::INFINITY, f32::NAN];
        assert_eq!(numbers.map(whole_part_of), [0, 65_535, 65_535, 0]);
    }

    #[test]
    fn the_nearest_whole_goes_up_from_the_half() {
        assert_eq!([1.49, 1.5].map(nearest_whole), [1, 2]);
    }
}
