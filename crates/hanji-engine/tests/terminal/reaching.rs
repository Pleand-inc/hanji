#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use hanji_engine::terminal::Place;

use crate::reading::after;

const WAYS_OUT: [&str; 12] = [
    "std::env",
    "std::fs",
    "std::io",
    "std::net",
    "std::os",
    "std::process",
    "std::thread",
    "std::time",
    "std::{",
    "print!",
    "println!",
    "extern ",
];

#[test]
fn a_query_a_directory_and_a_link_become_values_for_the_caller() {
    let text =
        "\x1B[c\x1B]7;file://example.com/tmp\x1B\\\x1B]8;;https://example.com\x1B\\x\x1B]8;;\x1B\\";
    let mut terminal = after((80, 24), text);
    assert_eq!(terminal.take_the_replies(), b"\x1B[?62;22;52c");
    let directory = terminal.directory().unwrap();
    assert_eq!(
        (directory.host(), directory.path()),
        ("example.com", "/tmp")
    );
    let link = terminal.link_at(Place::default()).unwrap();
    assert_eq!(
        terminal.address_of_the_link(link),
        Some("https://example.com")
    );
}

fn files_in(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                files_in(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

#[test]
fn the_code_names_no_file_no_connection_no_clock_no_thread_and_no_output() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for name in ["hanji-engine", "hanji-engine-rules"] {
        let files = files_in(&crates.join(name).join("src"));
        assert!(!files.is_empty(), "{name}");
        for file in files {
            let code = fs::read_to_string(&file).unwrap();
            for way_out in WAYS_OUT {
                assert!(
                    !code.contains(way_out),
                    "{} names {way_out}",
                    file.display()
                );
            }
        }
    }
}
