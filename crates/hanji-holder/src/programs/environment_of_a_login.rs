use std::ffi::OsStr;
use std::path::Path;

use hanji_system::Person;

use super::environment::{Variables, with_what_hanji_gives};

pub const FOLDER: &str = "PWD";

const LANGUAGES: [&str; 3] = ["LC_ALL", "LC_CTYPE", "LANG"];

fn names_a_language(variables: &Variables) -> bool {
    LANGUAGES
        .iter()
        .any(|name| variables.contains_key(OsStr::new(name)))
}

fn of_the_person(person: &Person) -> [(&str, &OsStr); 4] {
    [
        ("HOME", person.home.as_os_str()),
        ("USER", OsStr::new(&person.name)),
        ("LOGNAME", OsStr::new(&person.name)),
        ("SHELL", person.shell.as_os_str()),
    ]
}

pub fn of_a_program(given: Variables, person: &Person, folder: &Path) -> Variables {
    let mut given = with_what_hanji_gives(given);
    if !names_a_language(&given) {
        given.insert("LC_CTYPE".into(), "UTF-8".into());
    }
    for (name, value) in of_the_person(person) {
        given.insert(name.into(), value.to_owned());
    }
    given.insert(FOLDER.into(), folder.as_os_str().to_owned());
    given
}
