use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};

pub type Variables = BTreeMap<OsString, OsString>;

pub const AGENT_SECRET: &str = "HANJI_AGENT_SECRET";
pub const PROGRAM_OF_THE_HOLDER: &str = "HANJI_HOLDER";

const OF_THE_HOLDER_ALONE: [&str; 5] = [
    "XPC_SERVICE_NAME",
    "XPC_FLAGS",
    "OSC7577_TOKEN",
    AGENT_SECRET,
    PROGRAM_OF_THE_HOLDER,
];

pub fn with_what_hanji_gives(mut given: Variables) -> Variables {
    for name in OF_THE_HOLDER_ALONE {
        given.remove(OsStr::new(name));
    }
    for (name, value) in [
        ("TERM", "xterm-256color"),
        ("COLORTERM", "truecolor"),
        ("TERM_PROGRAM", "hanji"),
        ("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION")),
    ] {
        given.insert(name.into(), value.into());
    }
    given
}
