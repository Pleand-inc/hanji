use crate::catalogue::{Catalogue, Piece, Standing};
use crate::check::in_the_entry;
use crate::entry_fault::{Code, EntryFault};
use crate::fault::Fault;

fn code_of(piece: &Piece) -> Vec<Code> {
    let has_a_function = piece.defined_function().is_some();
    let held = [
        (has_a_function, Code::Function),
        (!piece.examples.items().is_empty(), Code::Example),
        (!piece.tokens().is_empty(), Code::Token),
    ];
    let held = held.into_iter().filter(|(is_held, _)| *is_held);
    held.map(|(_, code)| code).collect()
}

fn missing_code_of(piece: &Piece) -> Vec<Code> {
    let has_no_function = piece.function.value() == Some(&None);
    let has_no_example = piece.examples.value().is_some_and(Vec::is_empty);
    let missing = [
        (has_no_function, Code::Function),
        (has_no_example, Code::Example),
    ];
    let missing = missing.into_iter().filter(|(is_missing, _)| *is_missing);
    missing.map(|(_, code)| code).collect()
}

fn faults_in(piece: &Piece) -> Vec<EntryFault> {
    match piece.head.standing.value() {
        Some(Standing::Ready) => {
            let missing = missing_code_of(piece).into_iter();
            missing.map(EntryFault::ReadyWithout).collect()
        }
        Some(Standing::Proposed) => {
            let held = code_of(piece).into_iter();
            held.map(EntryFault::ProposedWith).collect()
        }
        None => Vec::new(),
    }
}

pub fn faults_of(catalogue: &Catalogue) -> Vec<Fault> {
    let pieces = catalogue.pieces().into_iter();
    pieces
        .flat_map(|(entry, piece)| in_the_entry(&entry, faults_in(piece)))
        .collect()
}
