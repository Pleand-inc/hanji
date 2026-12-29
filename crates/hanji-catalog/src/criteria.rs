use std::ops::RangeInclusive;

const CRITERIA_OF_WCAG: [(&str, RangeInclusive<u8>); 13] = [
    ("1.1", 1..=1),
    ("1.2", 1..=9),
    ("1.3", 1..=6),
    ("1.4", 1..=13),
    ("2.1", 1..=4),
    ("2.2", 1..=6),
    ("2.3", 1..=3),
    ("2.4", 1..=13),
    ("2.5", 1..=8),
    ("3.1", 1..=6),
    ("3.2", 1..=6),
    ("3.3", 1..=9),
    ("4.1", 2..=3),
];

pub fn is_a_criterion(written: &str) -> bool {
    CRITERIA_OF_WCAG
        .into_iter()
        .flat_map(|(guideline, counts)| counts.map(move |count| format!("{guideline}.{count}")))
        .any(|criterion| criterion == written)
}
