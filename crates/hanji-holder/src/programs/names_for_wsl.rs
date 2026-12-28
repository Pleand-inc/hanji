use std::ffi::OsString;

use super::environment::Variables;

const LIST: &str = "WSLENV";
const GIVEN_BY_HANJI: [&str; 3] = ["COLORTERM", "TERM_PROGRAM", "TERM_PROGRAM_VERSION"];

fn name_of(entry: &str) -> &str {
    entry.split_once('/').map_or(entry, |(name, _)| name)
}

fn with_what_is_missing(list: &str) -> String {
    let is_missing = |name: &&str| list.split(':').all(|entry| name_of(entry) != *name);
    let held = Some(list).filter(|list| !list.is_empty());
    let entries = held
        .into_iter()
        .chain(GIVEN_BY_HANJI.into_iter().filter(is_missing));
    entries.collect::<Vec<_>>().join(":")
}

pub fn with_the_names_for_wsl(mut given: Variables) -> Variables {
    let held: Vec<OsString> = given
        .extract_if(.., |name, _| name.eq_ignore_ascii_case(LIST))
        .map(|(_, list)| list)
        .collect();
    let list = match held.into_iter().next().unwrap_or_default().into_string() {
        Ok(list) => with_what_is_missing(&list).into(),
        Err(not_text) => not_text,
    };
    given.insert(LIST.into(), list);
    given
}
