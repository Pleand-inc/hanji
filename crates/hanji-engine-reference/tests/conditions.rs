#![cfg(test)]

use hanji_engine::terminal::{Size, Terminal};
use hanji_engine_reference::conditions::{broken_condition_of, broken_condition_of_the_replies};
use hanji_engine_reference::corpus::corpus_of_the_reference;
use hanji_engine_reference::draws::bytes_of_the_seed;

const SIZES: [Size; 3] = [
    Size {
        columns: 2,
        rows: 1,
    },
    Size {
        columns: 80,
        rows: 24,
    },
    Size {
        columns: 1_000,
        rows: 500,
    },
];
const INPUTS_OF_THE_CORPUS: usize = 3_271;
const RANDOM_STREAMS: u64 = 200;
const BYTES_OF_A_RANDOM_STREAM: usize = 2_000;
const BYTES_OF_A_CALL: usize = 500;

fn assert_that_the_conditions_hold(terminal: &mut Terminal, name: &str) {
    let replies = terminal.take_the_replies();
    let broken =
        broken_condition_of(terminal).or_else(|| broken_condition_of_the_replies(&replies));
    assert_eq!(broken, None, "{name} at {:?}", terminal.size());
}

#[test]
fn the_conditions_hold_after_each_input_of_the_corpus() {
    let corpus = corpus_of_the_reference().unwrap();
    assert_eq!(corpus.len(), INPUTS_OF_THE_CORPUS);
    for size in SIZES {
        for input in &corpus {
            let mut terminal = Terminal::new(size).unwrap();
            terminal.take(&input.bytes);
            assert_that_the_conditions_hold(&mut terminal, &input.file);
        }
    }
}

#[test]
fn the_conditions_hold_after_each_part_of_random_bytes() {
    for size in SIZES {
        for seed in 0..RANDOM_STREAMS {
            let mut terminal = Terminal::new(size).unwrap();
            for part in bytes_of_the_seed(seed, BYTES_OF_A_RANDOM_STREAM).chunks(BYTES_OF_A_CALL) {
                terminal.take(part);
                assert_that_the_conditions_hold(&mut terminal, &format!("seed {seed}"));
            }
        }
    }
}
