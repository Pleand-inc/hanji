#![cfg(test)]

use hanji_configuration::keys::Combination;
use hanji_configuration::pipe::order::{KeyFromEveryApp, Order};
use hanji_configuration::pipe::told::{KeysNotTaken, Told};

use super::its_options::alone_with_its_options;
use crate::orders::send;
use crate::stage::{Stage, wait_until};

pub fn answers(stage: &Stage) -> Vec<KeysNotTaken> {
    let told = stage.told().into_iter();
    told.filter_map(|told| {
        let Told::TheKeysNotTaken(keys) = told else {
            return None;
        };
        Some(keys)
    })
    .collect()
}

fn key(written: &str) -> KeyFromEveryApp {
    let combination = Combination::written(written).unwrap();
    KeyFromEveryApp {
        written: format!("global:{written}"),
        modifiers: combination.held.modifiers(),
        key: combination.key.into(),
    }
}

pub fn have_held(stage: &Stage, written: &[&str]) -> KeysNotTaken {
    let count = answers(stage).len();
    let keys = written.iter().map(|written| key(written)).collect();
    send(stage, &Order::TakeTheKeysFromEveryApp(keys));
    assert!(wait_until(|| answers(stage).len() > count));
    answers(stage).pop().unwrap()
}

pub fn alone_with_the_key(name: &str, test: impl FnOnce(&Stage)) {
    alone_with_its_options(name, |stage| {
        let not_taken = have_held(stage, &["ctrl+opt+enter"]);
        assert_eq!(not_taken, KeysNotTaken::default());
        test(stage);
    });
}
