use std::path::Path;

use hanji_app::addresses::{Opening, opening_of, opening_of_what_another_computer_shows};

use crate::fault::{Fault, demand};

const NAME_OF_THIS_COMPUTER: &str = "mac";
const NAME_OF_EVERY_COMPUTER_FOR_ITSELF: &str = "localhost";
const KINDS_WITH_AN_APP: [&str; 3] = ["http", "https", "mailto"];
const KIND_OF_A_FILE: &str = "file";

pub fn open_a_link(bytes: &[u8]) -> Result<(), Fault> {
    let address = String::from_utf8_lossy(bytes);
    check(&address, &opening_of(&address, NAME_OF_THIS_COMPUTER))?;
    let of_another = opening_of_what_another_computer_shows(&address, NAME_OF_THIS_COMPUTER);
    check(&address, &of_another)?;
    demand(
        !matches!(of_another, Opening::InTheFinder(_)) || names_a_computer(&address),
        "a file that another computer shows is of this one only when its address says so",
    )
}

fn check(address: &str, opening: &Opening) -> Result<(), Fault> {
    let kind = address
        .split_once(':')
        .map(|(kind, _)| kind.to_ascii_lowercase())
        .unwrap_or_default();
    let has_an_app = KINDS_WITH_AN_APP.contains(&kind.as_str());
    match opening {
        Opening::InItsApp(opened) => demand(
            has_an_app && opened == address,
            "an app opens an address of the web or of mail as it stands",
        ),
        Opening::InTheFinder(path) => demand(
            kind == KIND_OF_A_FILE && Path::new(path).exists(),
            "the Finder shows a file that is there",
        ),
        Opening::Refused(_) => demand(
            !has_an_app,
            "an address of the web or of mail is not refused",
        ),
    }
}

fn names_a_computer(address: &str) -> bool {
    address
        .split_once(':')
        .and_then(|(_, rest)| rest.strip_prefix("//"))
        .and_then(|rest| rest.split('/').next())
        .is_some_and(|host| {
            !host.is_empty() && !host.eq_ignore_ascii_case(NAME_OF_EVERY_COMPUTER_FOR_ITSELF)
        })
}

#[cfg(test)]
mod tests {
    use super::open_a_link;
    use std::fs;
    use std::path::Path;

    #[test]
    fn each_seed_passes() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/opening");
        for entry in fs::read_dir(folder).unwrap() {
            let file = entry.unwrap().path();
            if let Err(fault) = open_a_link(&fs::read(&file).unwrap()) {
                panic!("{}: {fault}", file.display());
            }
        }
    }

    #[test]
    fn a_file_that_is_there_passes_with_each_host() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
        for before in [
            "file:",
            "FILE://",
            "file://localhost",
            "file://MAC.local",
            "file://other",
        ] {
            if let Err(fault) = open_a_link(format!("{before}{path}").as_bytes()) {
                panic!("{before}: {fault}");
            }
        }
    }

    #[test]
    fn bytes_that_are_no_address_pass() {
        for bytes in [
            b"".as_slice(),
            b":",
            b"file:",
            b"file:%",
            b"file:///%ff%0",
            b"file:///\0",
            b"\xFF:",
        ] {
            if let Err(fault) = open_a_link(bytes) {
                panic!("{}: {fault}", bytes.escape_ascii());
            }
        }
    }
}
