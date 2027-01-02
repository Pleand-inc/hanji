#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use hanji_window::picture_of_the_notifications::{FILE_OF_THE_PICTURE, PICTURE, put_into};

const ANOTHER_PICTURE: &[u8] = b"the picture of another version";

struct Folder {
    place: PathBuf,
}

impl Folder {
    fn named(name: &str) -> Self {
        let place = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("hanji-picture-{}-{name}", process::id()));
        Self { place }
    }

    fn with_a_file_that_holds(name: &str, bytes: &[u8]) -> Self {
        let folder = Self::named(name);
        fs::create_dir_all(&folder.place).unwrap();
        fs::write(folder.file(), bytes).unwrap();
        folder
    }

    fn file(&self) -> PathBuf {
        self.place.join(FILE_OF_THE_PICTURE)
    }

    fn lets_nobody_write_the_file(&self, nobody_may: bool) {
        let mut permissions = fs::metadata(self.file()).unwrap().permissions();
        permissions.set_readonly(nobody_may);
        fs::set_permissions(self.file(), permissions).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.place).unwrap_or_default();
    }
}

#[test]
fn the_picture_is_put_into_a_folder_that_was_not_there() {
    let folder = Folder::named("new");
    assert_eq!(put_into(&folder.place).unwrap(), folder.file());
    assert!(fs::read(folder.file()).unwrap() == PICTURE);
}

#[test]
fn the_picture_takes_the_place_of_another_one() {
    let folder = Folder::with_a_file_that_holds("another", ANOTHER_PICTURE);
    put_into(&folder.place).unwrap();
    assert!(fs::read(folder.file()).unwrap() == PICTURE);
}

#[test]
fn a_file_that_holds_the_picture_is_not_written_again() {
    let folder = Folder::with_a_file_that_holds("there", PICTURE);
    folder.lets_nobody_write_the_file(true);
    assert_eq!(put_into(&folder.place).unwrap(), folder.file());
    folder.lets_nobody_write_the_file(false);
}

#[test]
fn a_file_that_nobody_may_write_keeps_its_picture_and_the_caller_is_told() {
    let folder = Folder::with_a_file_that_holds("closed", ANOTHER_PICTURE);
    folder.lets_nobody_write_the_file(true);
    assert!(put_into(&folder.place).is_err());
    assert_eq!(fs::read(folder.file()).unwrap(), ANOTHER_PICTURE);
    folder.lets_nobody_write_the_file(false);
}
