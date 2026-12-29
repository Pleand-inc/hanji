use crate::catalogue::Sentence;
use crate::entry::{Entries, ReadEntry};
use crate::entry_fault::EntryFault;
use crate::lists::numbers_in;

fn numbers_without_a_point(sentence: &Sentence) -> Vec<EntryFault> {
    let (Some(text), Some(points)) = (sentence.text.value(), sentence.points.value()) else {
        return Vec::new();
    };
    let numbers = numbers_in(text).into_iter();
    numbers
        .filter(|number| !points.contains(number))
        .map(EntryFault::NumberWithoutAPoint)
        .collect()
}

pub fn faults_in(read: &ReadEntry, entries: &Entries) -> Vec<EntryFault> {
    let mut faults = Vec::new();
    for sentence in &read.sentences {
        let points = sentence.points.items().iter();
        let lost = points.filter(|number| entries.with_the_number(number).is_none());
        faults.extend(lost.cloned().map(EntryFault::PointToNoEntry));
        faults.extend(numbers_without_a_point(sentence));
    }
    faults
}
