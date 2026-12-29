#![cfg(test)]
#![cfg(unix)]

use std::fs;
use std::panic;
use std::process;
use std::time::Duration;

use hanji_holder::records::{Keeping, Opening, Shelf, SystemDisk};

#[test]
fn a_panic_that_is_caught_is_in_the_log_with_its_place_and_without_its_words() {
    let folder = std::env::temp_dir().join(format!("hanji-{}-panic", process::id()));
    let path = folder.join("holder.log");
    let mut shelf = Shelf::in_folder(&folder, SystemDisk);
    let opening = Opening::of_what_was_found(shelf.read_records(), Vec::new());
    let keeping = Keeping::start(shelf, &path, opening).unwrap();
    keeping.log().take_the_panics_of_the_program();
    let line = line!() + 1;
    let caught = panic::catch_unwind(|| panic!("s3cr3t-7f"));
    drop(panic::take_hook());
    keeping.end(Duration::from_secs(20)).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(caught.is_err());
    assert_eq!(text.lines().count(), 1);
    assert!(text.contains(&format!("\"file\":\"{}\",\"line\":{line}}}", file!())));
    assert!(text.contains("\"kind\":\"panicked\""));
    assert!(!text.contains("s3cr3t-7f"));
}
