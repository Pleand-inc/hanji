use crate::catalogue::{About, Catalogue, Piece, Standing};
use crate::check::in_the_entry;
use crate::entry::{Entries, Field, Named, ReadEntry};
use crate::entry_fault::{EntryFault, Misnamed};
use crate::fault::Fault;
use crate::lists::ListName;

fn misnamed_in(field: &Field, number: &str, named: Option<&ReadEntry>) -> Option<Misnamed> {
    let list = ListName::of_the_number(number);
    if list.is_some_and(|list| !field.names.lists().contains(&list)) {
        return Some(Misnamed::OfAnotherList);
    }
    let Some(named) = named else {
        return Some(Misnamed::OfNoEntry);
    };
    let is_misplaced = field.names == Named::Meanings && named.about != Some(About::Meaning);
    is_misplaced.then_some(Misnamed::NoMeaning)
}

pub fn faults_in(read: &ReadEntry, entries: &Entries) -> Vec<EntryFault> {
    let mut faults = Vec::new();
    for field in &read.fields {
        for number in &field.numbers {
            let named = entries.with_the_number(number);
            let is_made_of_a_proposed_one = read.standing == Some(Standing::Ready)
                && named.is_some_and(|named| named.standing == Some(Standing::Proposed));
            let proposed = is_made_of_a_proposed_one.then_some(Misnamed::Proposed);
            let misnamed = misnamed_in(field, number, named);
            faults.extend(
                misnamed
                    .into_iter()
                    .chain(proposed)
                    .map(|fault| EntryFault::Names {
                        key: field.key.clone(),
                        number: number.clone(),
                        fault,
                    }),
            );
        }
    }
    faults
}

fn held_by(piece: &Piece) -> impl Iterator<Item = &String> {
    piece.slots().iter().flat_map(|slot| slot.holds.items())
}

impl Catalogue {
    fn is_or_holds(&self, first: &str, wanted: &str) -> bool {
        let mut reached = vec![first.to_owned()];
        let mut place = 0;
        while let Some(number) = reached.get(place).cloned() {
            if number == wanted {
                return true;
            }
            let held = self.component(&number).into_iter().flat_map(held_by);
            for number in held {
                if !reached.contains(number) {
                    reached.push(number.clone());
                }
            }
            place += 1;
        }
        false
    }
}

pub fn components_that_hold_themselves(catalogue: &Catalogue) -> Vec<Fault> {
    let components = catalogue.pieces().into_iter();
    let mut faults = Vec::new();
    for (entry, component) in components.filter(|(entry, _)| entry.list == ListName::Components) {
        let Some(own) = entry.number.as_deref() else {
            continue;
        };
        for (place, slot) in component.slots().iter().enumerate() {
            let held = slot.holds.items().iter();
            let through = held.filter(|number| catalogue.is_or_holds(number, own));
            let found = through.map(|number| EntryFault::Names {
                key: format!("structure.slots[{place}].holds"),
                number: number.clone(),
                fault: Misnamed::HoldsTheEntry,
            });
            faults.extend(in_the_entry(&entry, found.collect()));
        }
    }
    faults
}
