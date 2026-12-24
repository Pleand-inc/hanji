pub const MOST_BYTES_OF_A_MESSAGE: usize = 1_048_576;

#[must_use]
pub fn is_a_length(named: usize) -> bool {
    named != 0 && named <= MOST_BYTES_OF_A_MESSAGE
}

#[must_use]
pub fn rows_of_a_drawer(share: u16, rows_of_the_tab: u16) -> u16 {
    if rows_of_the_tab < 2 {
        0
    } else if share == 0 {
        1
    } else if share >= rows_of_the_tab {
        rows_of_the_tab - 1
    } else {
        share
    }
}

#[cfg(test)]
mod tests {
    use super::rows_of_a_drawer;

    #[test]
    fn a_share_leaves_a_row_to_both_parts_of_a_tab_of_two_rows_or_more() {
        for (share, rows_of_the_tab, rows) in [
            (0, 0, 0),
            (1, 1, 0),
            (0, 2, 1),
            (2, 2, 1),
            (1, 3, 1),
            (2, 3, 2),
            (u16::MAX, u16::MAX, u16::MAX - 1),
        ] {
            assert_eq!(
                rows_of_a_drawer(share, rows_of_the_tab),
                rows,
                "{share} of {rows_of_the_tab}"
            );
        }
    }
}
