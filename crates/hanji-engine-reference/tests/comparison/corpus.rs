#![cfg(test)]

use hanji_engine::terminal::Size;
use hanji_engine_reference::comparison::compare;
use hanji_engine_reference::corpus::corpus_of_the_reference;
use hanji_engine_reference::pieces::Stream;
use hanji_engine_reference::report::Outcome;

const SIZE: Size = Size {
    columns: 80,
    rows: 24,
};
const BYTES_OF_A_PART: usize = 64;
const FEWEST_INPUTS_THAT_ARE_COMPARED: usize = 250;

#[test]
fn inputs_of_the_corpus_that_the_spec_names_give_the_screen_of_the_reference() {
    let corpus = corpus_of_the_reference().unwrap();
    let mut compared = 0;
    let mut without_a_reference = 0;
    let mut faults = Vec::new();
    for input in &corpus {
        if !input.holds_only_what_the_spec_names() {
            continue;
        }
        let report = compare(&Stream::of_output(SIZE, &input.bytes), BYTES_OF_A_PART).unwrap();
        match &report.outcome {
            Outcome::NoReference { .. } => without_a_reference += 1,
            Outcome::Same | Outcome::LeftAtARowOfTheTable { .. } => compared += 1,
            Outcome::Differs { .. } => {
                compared += 1;
                faults.push(format!("{}: {report}", input.file));
            }
        }
    }
    println!(
        "{compared} of {} inputs were compared, and at {without_a_reference} the reference failed",
        corpus.len()
    );
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    assert!(
        compared >= FEWEST_INPUTS_THAT_ARE_COMPARED,
        "only {compared} inputs were compared"
    );
}
