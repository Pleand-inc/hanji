#![cfg(test)]

use std::path::Path;

use hanji_app::used_folders::{named_from_the_home, path_of};

#[cfg(windows)]
const HOME: &str = r"C:\Users\person";
#[cfg(windows)]
const NAMES: [(&str, &str); 9] = [
    (r"C:\Users\person\work\a b", "~/work/a b"),
    (r"~\work\a b", "~/work/a b"),
    ("~/work/a b/", "~/work/a b"),
    (r"C:\Users\person", "~/"),
    ("~", "~/"),
    (r"C:\work\", r"C:\work"),
    ("C:/work", r"C:\work"),
    (r"C:\", r"C:\"),
    (r"\\localhost\C$\work", r"\\localhost\C$\work"),
];

#[cfg(unix)]
const HOME: &str = "/Users/person";
#[cfg(unix)]
const NAMES: [(&str, &str); 7] = [
    ("/Users/person/work/a b", "~/work/a b"),
    ("~/work/a b/", "~/work/a b"),
    ("/Users/person", "~/"),
    ("~/", "~/"),
    ("/usr/share/", "/usr/share"),
    ("/", "/"),
    ("/Users/person-2", "/Users/person-2"),
];

#[test]
fn a_folder_has_one_name_however_it_is_written() {
    for (written, name) in NAMES {
        assert_eq!(named_from_the_home(written, Path::new(HOME)), name);
    }
}

#[test]
fn the_name_of_a_folder_gives_its_path() {
    let home = Path::new(HOME);
    for (written, name) in NAMES {
        assert_eq!(path_of(name, home), path_of(written, home));
    }
}
