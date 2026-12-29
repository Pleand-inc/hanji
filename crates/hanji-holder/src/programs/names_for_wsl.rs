use std::ffi::OsString;

use super::environment::Variables;

const LIST: &str = "WSLENV";
const GIVEN_TO_EACH_TERMINAL: [&str; 3] = ["COLORTERM", "TERM_PROGRAM", "TERM_PROGRAM_VERSION"];
pub const ENTRIES_OF_AN_AGENT_TERMINAL: [&str; 2] = ["HANJI_AGENT_SECRET", "HANJI_HOLDER/p"];

fn name_of(entry: &str) -> &str {
    entry.split_once('/').map_or(entry, |(name, _)| name)
}

fn is_of_the_person(entry: &&str) -> bool {
    ENTRIES_OF_AN_AGENT_TERMINAL
        .iter()
        .all(|own| name_of(own) != name_of(entry))
}

fn with_what_hanji_names(list: &str, of_this_terminal: &[&str]) -> String {
    let held: Vec<&str> = Some(list)
        .filter(|list| !list.is_empty())
        .into_iter()
        .flat_map(|list| list.split(':'))
        .filter(is_of_the_person)
        .collect();
    let is_missing = |name: &&str| held.iter().all(|entry| name_of(entry) != *name);
    let missing: Vec<&str> = GIVEN_TO_EACH_TERMINAL
        .into_iter()
        .filter(is_missing)
        .collect();
    [held, missing, of_this_terminal.to_vec()]
        .concat()
        .join(":")
}

pub fn with_the_names_for_wsl(mut given: Variables, of_this_terminal: &[&str]) -> Variables {
    let held: Vec<OsString> = given
        .extract_if(.., |name, _| name.eq_ignore_ascii_case(LIST))
        .map(|(_, list)| list)
        .collect();
    let list = match held.into_iter().next().unwrap_or_default().into_string() {
        Ok(list) => with_what_hanji_names(&list, of_this_terminal).into(),
        Err(not_text) => not_text,
    };
    given.insert(LIST.into(), list);
    given
}
