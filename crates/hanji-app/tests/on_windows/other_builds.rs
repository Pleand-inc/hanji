#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use hanji_app::holder::installation::Installation;
use hanji_app::holder::link::{Happened, Link};

use crate::stage::{HOLDER, Stage, program_that_was_built, put_the_programs_into, wait_until};

const COMMIT: &[u8] = b"unbuilt";
const ANOTHER_COMMIT: &[u8] = b"another";
const VERSION_AFTER_EVERY_OTHER: &str = "999.0.0";

fn put_a_holder_of_another_commit_at(place: &Path) {
    let mut bytes = fs::read(program_that_was_built(HOLDER)).unwrap();
    let places: Vec<usize> = bytes
        .windows(COMMIT.len())
        .enumerate()
        .filter(|(_, held)| *held == COMMIT)
        .map(|(place, _)| place)
        .collect();
    for place in places {
        bytes[place..place + COMMIT.len()].copy_from_slice(ANOTHER_COMMIT);
    }
    fs::write(place, bytes).unwrap();
}

fn line_of_the_version_of(holder: &Path) -> String {
    let told = Command::new(holder).arg("--version").output().unwrap();
    String::from_utf8(told.stdout).unwrap()
}

#[test]
fn an_app_attaches_to_a_holder_of_another_build_and_shows_its_tab() {
    let stage = Stage::named("another-build");
    let of_another_build = stage.room.at("of-another-build");
    put_the_programs_into(&of_another_build);
    let another_holder = of_another_build.join(HOLDER);
    put_a_holder_of_another_commit_at(&another_holder);
    assert_ne!(
        line_of_the_version_of(&another_holder),
        line_of_the_version_of(&stage.programs.join(HOLDER))
    );
    let mut window = stage.opens_a_window_with_the_app_in(&of_another_build);
    window.until_it_shows_a_prompt();
    window.types_the_line("echo of-another-build");
    window.until_it_shows_the_line("of-another-build");
    window.closes().unwrap();
    let holder = stage.holder();

    let mut window = stage.opens_a_window();

    window.until_it_shows_the_line("of-another-build");
    assert_eq!(stage.holder(), holder);
    assert_eq!(
        stage.program_of_the_holder(),
        fs::canonicalize(another_holder).unwrap()
    );
}

#[test]
fn a_newer_app_goes_on_with_an_older_holder_and_ends_it_not() {
    let stage = Stage::named("older-holder");
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();
    let holder = stage.holder();
    let installation = Installation::in_a_folder(stage.folder.clone(), stage.programs.clone());
    let mut link = Link::of(installation, VERSION_AFTER_EVERY_OTHER);
    let mut happened = Vec::new();

    link.try_to_attach(Instant::now());
    wait_until("the notice of the older holder", || {
        happened.extend(link.advance(Instant::now()));
        happened.contains(&Happened::TheOldVersionGoesOn)
    });

    assert!(link.is_attached());
    window.types_the_line("echo still-attached");
    window.until_it_shows_the_line("still-attached");
    assert_eq!(stage.holder(), holder);
}
