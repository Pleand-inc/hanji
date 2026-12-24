#![cfg(test)]

use hanji_channel::{Attempts, CodeOutcome};

const TEN_MINUTES: u64 = 600_000;

fn after(outcomes: &[CodeOutcome]) -> Attempts {
    let mut attempts = Attempts::none();
    for outcome in outcomes {
        attempts.note(*outcome, 1_000);
    }
    attempts
}

#[test]
fn three_failed_codes_in_a_row_stop_the_pairing_for_ten_minutes() {
    let two = after(&[CodeOutcome::Failed, CodeOutcome::Failed]);
    assert_eq!(two.next_code_at(1_000), None);
    let mut three = after(&[CodeOutcome::Failed; 3]);
    let next = 1_000 + TEN_MINUTES;
    assert_eq!(three.next_code_at(1_000), Some(next));
    assert_eq!(three.next_code_at(next - 1), Some(next));
    assert_eq!(three.next_code_at(next), None);

    three.note(CodeOutcome::Failed, next);
    assert_eq!(three.next_code_at(next), None);
}

#[test]
fn a_code_that_nobody_entered_neither_counts_nor_breaks_the_row() {
    let attempts = after(&[
        CodeOutcome::Failed,
        CodeOutcome::Failed,
        CodeOutcome::NobodyEntered,
    ]);
    assert_eq!(attempts.next_code_at(1_000), None);
    let attempts = after(&[
        CodeOutcome::Failed,
        CodeOutcome::Failed,
        CodeOutcome::NobodyEntered,
        CodeOutcome::Failed,
    ]);
    assert!(attempts.next_code_at(1_000).is_some());
}

#[test]
fn a_code_that_served_breaks_the_row() {
    let attempts = after(&[
        CodeOutcome::Failed,
        CodeOutcome::Failed,
        CodeOutcome::Matched,
        CodeOutcome::Failed,
    ]);
    assert_eq!(attempts.next_code_at(1_000), None);
}
