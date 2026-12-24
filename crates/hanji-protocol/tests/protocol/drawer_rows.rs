#![cfg(test)]

use hanji_protocol::drawer_rows::{Rows, rows_beside_an_open_drawer};

#[test]
fn an_open_drawer_takes_two_fifths_of_the_rows_and_five_at_least() {
    let rows_of_a_tab_the_agent_and_the_drawer = [
        (50, 30, 20),
        (54, 33, 21),
        (15, 9, 6),
        (12, 7, 5),
        (10, 5, 5),
        (9, 5, 4),
        (2, 1, 1),
        (1, 1, 0),
        (u16::MAX, 39_321, 26_214),
    ];
    for (rows, of_the_agent, of_the_drawer) in rows_of_a_tab_the_agent_and_the_drawer {
        assert_eq!(
            rows_beside_an_open_drawer(rows),
            Rows {
                of_the_agent,
                of_the_drawer
            },
            "{rows}"
        );
    }
}
