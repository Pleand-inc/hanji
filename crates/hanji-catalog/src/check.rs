mod code;
mod names;
mod sentences;
mod slots;
mod standing;
mod twice;

use hanji_app::configuration::shipped::Shipped;

use crate::catalogue::Catalogue;
use crate::default_configuration::DefaultConfiguration;
use crate::entry::{Entry, ReadEntry};
use crate::entry_fault::EntryFault;
use crate::fault::Fault;

fn in_the_entry(entry: &Entry, faults: Vec<EntryFault>) -> Vec<Fault> {
    let faults = faults.into_iter().map(|fault| Fault::InAnEntry {
        entry: entry.clone(),
        fault,
    });
    faults.collect()
}

fn faults_in_each(
    entries: &[ReadEntry],
    faults_in: impl Fn(&ReadEntry) -> Vec<EntryFault>,
) -> Vec<Fault> {
    let faults = entries.iter();
    faults
        .flat_map(|read| in_the_entry(&read.entry, faults_in(read)))
        .collect()
}

#[must_use]
pub fn faults_of(bytes: &[u8], shipped: &Shipped) -> Vec<Fault> {
    let catalogue = match Catalogue::read(bytes) {
        Ok(catalogue) => catalogue,
        Err(cause) => return vec![Fault::NoCatalogue(cause)],
    };
    let entries = catalogue.entries();
    let mut faults = faults_in_each(&entries.all, |read| read.faults.clone());
    faults.extend(faults_in_each(&entries.all, |read| {
        names::faults_in(read, &entries)
    }));
    faults.extend(faults_in_each(&entries.all, |read| {
        sentences::faults_in(read, &entries)
    }));
    faults.extend(twice::faults_of(&catalogue, &entries));
    faults.extend(names::components_that_hold_themselves(&catalogue));
    faults.extend(standing::faults_of(&catalogue));
    faults.extend(slots::faults_of(&catalogue));
    match DefaultConfiguration::of(shipped) {
        Ok(default) => faults.extend(code::faults_of(&catalogue, &default)),
        Err(cause) => faults.push(Fault::NotLoaded(cause)),
    }
    faults
}
