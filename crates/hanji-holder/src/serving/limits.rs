#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Limits {
    pub terminals: usize,
    pub viewers: usize,
    pub connections_beside_the_viewers: usize,
    pub connections_for_acts: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            terminals: 128,
            viewers: 16,
            connections_beside_the_viewers: 64,
            connections_for_acts: 8,
        }
    }
}

pub const MOST_UNTAKEN_SCREENS: usize = 2;
pub const MOST_UNANSWERED_REQUESTS: usize = 128;
pub const MOST_WAITING_REFUSALS: usize = 1_024;
pub const MOST_ROWS_OF_A_READING: u32 = 1_000;
pub const MOST_BYTES_MADE_AT_ONCE: usize = 384 * 1_024;

const FEWEST_COLUMNS: u16 = 2;
const MOST_COLUMNS: u16 = 1_000;
const FEWEST_ROWS: u16 = 1;
const MOST_ROWS: u16 = 500;

pub fn a_terminal_takes(columns: u16, rows: u16) -> bool {
    (FEWEST_COLUMNS..=MOST_COLUMNS).contains(&columns) && (FEWEST_ROWS..=MOST_ROWS).contains(&rows)
}
