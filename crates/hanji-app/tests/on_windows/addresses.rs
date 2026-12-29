#![cfg(test)]

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use hanji_app::addresses::{Opening, opening_of};

const OF_ANOTHER_COMPUTER: &str = "다른 컴퓨터의 파일이라 열 수 없어요";
const GONE: &str = "파일을 찾지 못했어요. 옮겼거나 지웠는지 확인해 주세요";
const THIS_COMPUTER: &str = "pc";
const FILE_OF_THE_CRATE: &str = "Cargo.toml";

struct Folder(PathBuf);

impl Folder {
    fn named(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("hanji-app-{}-{name}", process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    fn with_the_file(&self, name: &str) -> String {
        let file = self.0.join(name);
        fs::write(&file, "").unwrap();
        file.to_str().unwrap().to_owned()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}

fn written_in_an_address(path: &str) -> String {
    let mut written = String::new();
    for byte in path.bytes() {
        match byte {
            b'\\' => written.push('/'),
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b':' | b'.' | b'-' | b'_' => {
                written.push(char::from(byte));
            }
            _ => write!(written, "%{byte:02X}").unwrap(),
        }
    }
    written
}

fn file_of_the_crate() -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE_OF_THE_CRATE);
    file.to_str().unwrap().to_owned()
}

#[test]
fn a_file_on_a_drive_is_shown_at_its_path_of_windows_with_or_without_the_host_localhost() {
    let folder = Folder::named("a b");
    let file = folder.with_the_file("notes.md");
    let written = written_in_an_address(&file);
    assert!(written.contains("a%20b/notes.md"), "{written}");

    for host in ["", "localhost"] {
        let address = format!("file://{host}/{written}");
        assert_eq!(
            opening_of(&address, THIS_COMPUTER),
            Opening::InTheFinder(file.clone())
        );
    }
}

#[test]
fn the_bytes_of_a_name_in_korean_are_read_as_utf_8() {
    let folder = Folder::named("korean");
    let file = folder.with_the_file("메모.md");
    let written = written_in_an_address(&file);
    assert!(written.ends_with("/%EB%A9%94%EB%AA%A8.md"), "{written}");

    let opening = opening_of(&format!("file:///{written}"), THIS_COMPUTER);

    assert_eq!(opening, Opening::InTheFinder(file));
}

#[test]
fn a_path_without_a_drive_is_on_the_drive_of_the_folder_of_the_app() {
    let file = file_of_the_crate();
    let (_, without_the_drive) = file.split_once(':').unwrap();
    let address = format!("file://{}", written_in_an_address(without_the_drive));

    assert_eq!(
        opening_of(&address, THIS_COMPUTER),
        Opening::InTheFinder(file)
    );
}

#[test]
fn a_path_that_does_not_begin_with_a_slash_is_in_the_folder_of_the_app() {
    let opening = opening_of(&format!("file:{FILE_OF_THE_CRATE}"), THIS_COMPUTER);

    assert_eq!(opening, Opening::InTheFinder(file_of_the_crate()));
}

#[test]
fn a_share_of_another_computer_and_a_device_are_refused_as_of_another_computer() {
    for address in [
        "file:////server/share/notes.md",
        "file:///%5C%5Cserver%5Cshare%5Cnotes.md",
        "file:///C:/work/NUL",
    ] {
        assert_eq!(
            opening_of(address, THIS_COMPUTER),
            Opening::Refused(OF_ANOTHER_COMPUTER),
            "{address}"
        );
    }
}

#[test]
fn a_file_that_is_not_at_its_path_is_refused_as_gone() {
    let folder = Folder::named("gone");
    let gone = written_in_an_address(&folder.0.join("gone.md").to_string_lossy());
    for address in [
        format!("file:///{gone}"),
        "file:///home/ada/notes.md".to_owned(),
    ] {
        assert_eq!(
            opening_of(&address, THIS_COMPUTER),
            Opening::Refused(GONE),
            "{address}"
        );
    }
}
