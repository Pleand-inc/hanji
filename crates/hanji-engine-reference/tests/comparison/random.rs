#![cfg(test)]

use std::num::NonZero;
use std::thread;

use hanji_engine_reference::comparison::compare;
use hanji_engine_reference::draws::bytes_of_the_seed;
use hanji_engine_reference::generator::stream_driven_by;
use hanji_engine_reference::report::{Outcome, Report};

const STREAMS: u64 = 40_000;
const BYTES_THAT_DRIVE_A_STREAM: usize = 600;
const BYTES_OF_A_PART: usize = 64;
const FEWEST_STREAMS_THAT_ARE_COMPARED_TO_THEIR_END: usize = 11_900;

fn reports_of(seeds: impl Iterator<Item = u64>) -> Vec<(u64, Report)> {
    seeds
        .map(|seed| {
            let stream = stream_driven_by(&bytes_of_the_seed(seed, BYTES_THAT_DRIVE_A_STREAM));
            (seed, compare(&stream, BYTES_OF_A_PART).unwrap())
        })
        .collect()
}

fn reports_of_every_stream() -> Vec<(u64, Report)> {
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    thread::scope(|scope| {
        let running = (0..threads)
            .map(|first| scope.spawn(move || reports_of((0..STREAMS).skip(first).step_by(threads))))
            .collect::<Vec<_>>();
        running
            .into_iter()
            .flat_map(|thread| thread.join().unwrap())
            .collect()
    })
}

#[test]
fn streams_of_random_sequences_give_the_screen_of_the_reference() {
    let mut compared_to_the_end = 0;
    let mut left_at_a_row = 0;
    let mut without_a_reference = 0;
    let mut faults = Vec::new();
    for (seed, report) in reports_of_every_stream() {
        match &report.outcome {
            Outcome::Same => compared_to_the_end += 1,
            Outcome::LeftAtARowOfTheTable { .. } => left_at_a_row += 1,
            Outcome::NoReference { .. } => without_a_reference += 1,
            Outcome::Differs { .. } => faults.push(format!("seed {seed}: {report}")),
        }
    }
    println!(
        "{compared_to_the_end} of {STREAMS} streams were compared to their end, {left_at_a_row} \
         were left at a row of the table, and at {without_a_reference} the reference failed"
    );
    assert!(
        faults.is_empty(),
        "{} of {STREAMS} streams differ\n{}",
        faults.len(),
        faults.join("\n")
    );
    assert!(
        compared_to_the_end >= FEWEST_STREAMS_THAT_ARE_COMPARED_TO_THEIR_END,
        "only {compared_to_the_end} streams were compared to their end"
    );
}
