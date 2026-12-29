use crate::catalogue::{Catalogue, Piece, Standing};
use crate::components::fault::ComponentFault;
use crate::entry::Entry;
use crate::lists::ListName;
use crate::tokens::probe::Probe;

impl Probe {
    fn numbers_of_the_tokens_that_change(&self, examples: &[String]) -> Vec<String> {
        let changing = self.all.iter().filter(|probed| {
            let mut changes = probed.changes.iter();
            changes.any(|change| examples.contains(&change.example))
        });
        let letter = ListName::Tokens.letter();
        changing
            .map(|probed| format!("{letter}-{}", probed.token))
            .collect()
    }
}

fn faults_in(entry: &Entry, piece: &Piece, probe: &Probe) -> Vec<ComponentFault> {
    let named = piece.tokens();
    let read = probe.numbers_of_the_tokens_that_change(&piece.names_of_examples());
    let not_read = named.iter().filter(|token| !read.contains(token));
    let not_named = read.iter().filter(|token| !named.contains(token));
    let not_read = not_read.map(|token| ComponentFault::NoTokenOfItsExamples {
        entry: entry.clone(),
        token: token.clone(),
    });
    let not_named = not_named.map(|token| ComponentFault::TokenNotNamed {
        entry: entry.clone(),
        token: token.clone(),
    });
    not_read.chain(not_named).collect()
}

#[must_use]
pub fn faults_of(catalogue: &Catalogue, probe: &Probe) -> Vec<ComponentFault> {
    let pieces = catalogue.pieces().into_iter();
    pieces
        .filter(|(_, piece)| piece.head.standing.value() == Some(&Standing::Ready))
        .flat_map(|(entry, piece)| faults_in(&entry, piece, probe))
        .collect()
}
