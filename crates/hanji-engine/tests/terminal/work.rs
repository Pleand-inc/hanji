#![cfg(test)]

use std::time::{Duration, Instant};

use crate::reading::{after, full_of_letters};

const LAST_BYTES: [&str; 10] = ["S", "T", "L", "M", "@", "P", "X", "J", "K", "b"];
const SEQUENCES_OF_A_PASS: usize = 100;
const PASSES: usize = 20;
const MOST_TIMES_THE_WORK: u32 = 10;

fn least_time_for(sequence: &str) -> Duration {
    let mut terminal = after((80, 24), &full_of_letters(80, 24));
    let pass = format!("\x1B[3;5H{sequence}").repeat(SEQUENCES_OF_A_PASS);
    (0..PASSES)
        .map(|_| {
            let start = Instant::now();
            terminal.take(pass.as_bytes());
            start.elapsed()
        })
        .min()
        .unwrap()
}

#[test]
fn a_count_of_65535_takes_no_time_beyond_that_of_the_count_80_on_a_screen_of_80_by_24() {
    for last in LAST_BYTES {
        let with_80 = least_time_for(&format!("\x1B[80{last}"));
        let with_65535 = least_time_for(&format!("\x1B[65535{last}"));
        assert!(
            with_65535 <= with_80 * MOST_TIMES_THE_WORK,
            "{last}: {with_65535:?} and {with_80:?}"
        );
    }
}
