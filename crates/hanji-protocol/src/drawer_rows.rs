use crate::rules::rows_of_a_drawer;

const ROWS_FROM_WHICH_THE_SHARE_HOLDS: u16 = 10;
const FEWEST_ROWS_OF_A_DRAWER: u16 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rows {
    pub of_the_agent: u16,
    pub of_the_drawer: u16,
}

#[must_use]
pub fn rows_beside_an_open_drawer(rows_of_the_tab: u16) -> Rows {
    let share = if rows_of_the_tab < ROWS_FROM_WHICH_THE_SHARE_HOLDS {
        rows_of_the_tab / 2
    } else {
        two_fifths_of(rows_of_the_tab).max(FEWEST_ROWS_OF_A_DRAWER)
    };
    let of_the_drawer = rows_of_a_drawer(share, rows_of_the_tab);
    Rows {
        of_the_agent: rows_of_the_tab.saturating_sub(of_the_drawer),
        of_the_drawer,
    }
}

fn two_fifths_of(rows: u16) -> u16 {
    rows / 5 * 2 + rows % 5 * 2 / 5
}
