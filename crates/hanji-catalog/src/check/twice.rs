use crate::catalogue::Catalogue;
use crate::entry::{Entries, Entry};
use crate::fault::{Fault, Shared};

fn held_twice(held: &[(Entry, String)], shared: Shared) -> Vec<Fault> {
    let later = held.iter().enumerate();
    later
        .filter_map(|(place, (entry, value))| {
            let mut earlier = held.iter().take(place);
            let (first, _) = earlier.find(|(_, held)| held == value)?;
            Some(Fault::InTwoEntries {
                entries: [first.clone(), entry.clone()],
                shared,
                value: value.clone(),
            })
        })
        .collect()
}

pub fn faults_of(catalogue: &Catalogue, entries: &Entries) -> Vec<Fault> {
    let mut numbers = Vec::new();
    for read in &entries.all {
        let number = read.entry.number.clone();
        numbers.extend(number.map(|number| (read.entry.clone(), number)));
    }
    let mut korean_names = Vec::new();
    let mut functions = Vec::new();
    for (entry, piece) in catalogue.pieces() {
        let name = piece.head.name_in_hangul().map(str::to_owned);
        let function = piece.defined_function().map(str::to_owned);
        korean_names.extend(name.map(|name| (entry.clone(), name)));
        functions.extend(function.map(|function| (entry, function)));
    }
    let mut faults = held_twice(&numbers, Shared::Number);
    faults.extend(held_twice(&korean_names, Shared::KoreanName));
    faults.extend(held_twice(&functions, Shared::Function));
    faults
}
