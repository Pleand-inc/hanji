use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use super::person::Person;

pub type Variables = BTreeMap<OsString, OsString>;

pub const AGENT_SECRET: &str = "HANJI_AGENT_SECRET";
pub const PROGRAM_OF_THE_HOLDER: &str = "HANJI_HOLDER";
pub const FOLDER: &str = "PWD";

const OF_THE_HOLDER_ALONE: [&str; 5] = [
    "XPC_SERVICE_NAME",
    "XPC_FLAGS",
    "OSC7577_TOKEN",
    AGENT_SECRET,
    PROGRAM_OF_THE_HOLDER,
];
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

pub fn of_a_program(mut given: Variables, person: &Person, folder: &Path) -> Variables {
    for name in OF_THE_HOLDER_ALONE {
        given.remove(OsStr::new(name));
    }
    if !names_a_language(&given) {
        given.insert("LC_CTYPE".into(), "UTF-8".into());
    }
    for (name, value) in [
        ("TERM", "xterm-256color"),
        ("COLORTERM", "truecolor"),
        ("TERM_PROGRAM", "hanji"),
        ("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION")),
    ] {
        given.insert(name.into(), value.into());
    }
    for (name, value) in of_the_person(person) {
        given.insert(name.into(), value.to_owned());
    }
    given.insert(FOLDER.into(), folder.as_os_str().to_owned());
    given
}
