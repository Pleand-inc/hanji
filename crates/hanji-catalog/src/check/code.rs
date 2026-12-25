use hanji_app::configuration::examples::KindOfExample;

use crate::catalogue::{Catalogue, Piece};
use crate::check::in_the_entry;
use crate::default_configuration::{DefaultConfiguration, DefaultExample};
use crate::entry::Entry;
use crate::entry_fault::EntryFault;
use crate::fault::Fault;
use crate::lists::ListName;

fn faults_of_the_example(
    (list, piece): (ListName, &Piece),
    example: &DefaultExample,
) -> Vec<EntryFault> {
    let name = &example.name;
    let is_a_pattern = list == ListName::Patterns;
    let mut faults = Vec::new();
    if (example.kind == KindOfExample::Window) != is_a_pattern {
        faults.push(EntryFault::ExampleOfAnotherKind(name.clone()));
    }
    let function = piece.defined_function().filter(|_| !is_a_pattern);
    let missing = function.filter(|function| !example.calls.iter().any(|call| call == function));
    faults.extend(missing.map(|function| EntryFault::ExampleWithoutACall {
        example: name.clone(),
        function: function.to_owned(),
    }));
    faults
}

impl DefaultConfiguration {
    fn first_out_of_order(&self, names: &[String]) -> Option<String> {
        let places = names.iter().filter_map(|name| {
            let mut examples = self.examples.iter();
            let place = examples.position(|example| example.name == *name)?;
            Some((place, name))
        });
        let places: Vec<(usize, &String)> = places.collect();
        let mut neighbours = places.windows(2);
        neighbours.find_map(|neighbours| match neighbours {
            [(before, _), (place, name)] if place <= before => Some((*name).clone()),
            _ => None,
        })
    }

    fn faults_in(&self, entry: &Entry, piece: &Piece) -> Vec<Fault> {
        let mut faults = Vec::new();
        let function = piece.defined_function().map(str::to_owned);
        let undefined = function.filter(|function| !self.names.contains(function));
        faults.extend(undefined.map(EntryFault::FunctionNotDefined));
        let names = piece.names_of_examples();
        for name in &names {
            match self.example(name) {
                Some(example) => {
                    faults.extend(faults_of_the_example((entry.list, piece), example));
                }
                None => faults.push(EntryFault::ExampleNotDeclared(name.clone())),
            }
        }
        let misplaced = self.first_out_of_order(&names);
        faults.extend(misplaced.map(EntryFault::ExampleOutOfOrder));
        in_the_entry(entry, faults)
    }
}

impl Catalogue {
    fn may_name(&self, example: &str) -> bool {
        let state = example.split_once('/').map(|(_, state)| state);
        self.pieces().iter().any(|(_, piece)| {
            let is_nameless = piece.head.name_in_hangul().is_none();
            let states = piece.examples.items();
            piece.names_of_examples().iter().any(|name| name == example)
                || is_nameless && states.iter().any(|held| Some(held.as_str()) == state)
        })
    }

    fn has_the_function(&self, functions: &[String]) -> bool {
        self.pieces().iter().any(|(_, piece)| {
            let function = piece.defined_function();
            function.is_some_and(|own| functions.iter().any(|function| function == own))
        })
    }

    fn faults_of_the_tokens(&self, default: &DefaultConfiguration) -> Vec<Fault> {
        let mut faults = Vec::new();
        let mut known = Vec::new();
        for (place, token) in (1..).zip(&self.tokens) {
            let Some(name) = token.name.value() else {
                continue;
            };
            if !default.tokens.contains(name) {
                let entry = Entry::of_a_token(place, token);
                faults.extend(in_the_entry(&entry, vec![EntryFault::NoSuchToken]));
            }
            known.push(name);
        }
        let without_an_entry = default.tokens.iter().filter(|name| !known.contains(name));
        faults.extend(without_an_entry.cloned().map(Fault::TokenOfNoEntry));
        faults
    }
}

pub fn faults_of(catalogue: &Catalogue, default: &DefaultConfiguration) -> Vec<Fault> {
    let mut faults = Vec::new();
    for (entry, piece) in catalogue.pieces() {
        faults.extend(default.faults_in(&entry, piece));
    }
    let examples = default.examples.iter().map(|example| &example.name);
    let unnamed = examples.filter(|name| !catalogue.may_name(name));
    faults.extend(unnamed.cloned().map(Fault::ExampleOfNoEntry));
    let parts = default.parts.iter();
    let unnamed = parts.filter(|part| !catalogue.has_the_function(&part.functions));
    faults.extend(unnamed.map(|part| Fault::PartOfNoEntry {
        part: part.name,
        functions: part.functions.clone(),
    }));
    faults.extend(catalogue.faults_of_the_tokens(default));
    faults
}
