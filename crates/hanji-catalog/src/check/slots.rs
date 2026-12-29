use crate::catalogue::{Catalogue, Piece, Slot};
use crate::check::in_the_entry;
use crate::entry::Entry;
use crate::entry_fault::{EntryFault, TakenInASlot};
use crate::fault::Fault;
use crate::lists::ListName;

impl Catalogue {
    fn taken_in(&self, slot: &Slot) -> Vec<TakenInASlot> {
        let mut taken = Vec::new();
        for number in slot.holds.items() {
            let held = self.component(number).and_then(Piece::takes);
            let meanings = held.unwrap_or_default().iter();
            taken.extend(meanings.map(|meaning| TakenInASlot {
                slot: slot.told().to_owned(),
                component: number.clone(),
                meaning: meaning.clone(),
            }));
        }
        taken
    }

    fn faults_in_the_slots(&self, entry: &Entry, piece: &Piece) -> Vec<Fault> {
        let own = piece.takes().filter(|_| entry.list == ListName::Components);
        let mut faults = Vec::new();
        for slot in piece.slots() {
            let allowed = slot.allows.value();
            for taken in self.taken_in(slot) {
                let meaning = &taken.meaning;
                if allowed.is_some_and(|allowed| !allowed.contains(meaning)) {
                    faults.push(EntryFault::MeaningNotAllowed(taken.clone()));
                }
                if own.is_some_and(|own| !own.contains(meaning)) {
                    faults.push(EntryFault::MeaningNotTaken(taken));
                }
            }
        }
        in_the_entry(entry, faults)
    }
}

pub fn faults_of(catalogue: &Catalogue) -> Vec<Fault> {
    let pieces = catalogue.pieces().into_iter();
    pieces
        .flat_map(|(entry, piece)| catalogue.faults_in_the_slots(&entry, piece))
        .collect()
}
