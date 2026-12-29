use hanji_protocol::first::BYTES_OF_THE_NUMBER_OF_A_HOLDER;
use serde::Deserialize;

use super::shared::{Shared, WrittenColors, WrittenEngine};
use crate::moments::WrittenAt;
use crate::programs::WrittenPrograms;
use crate::records::OpeningWithoutTexts;
use crate::serving::handing_the_reach_on::WrittenReach;
use crate::serving::processes::WrittenProcesses;
use crate::tabs::WrittenTabsWithoutTexts;

#[derive(Debug, Deserialize)]
pub struct SharedWithoutTexts {
    written_at: WrittenAt,
    number_of_the_holder: [u8; BYTES_OF_THE_NUMBER_OF_A_HOLDER],
    connections_made: u64,
    moments: u64,
    number_of_the_last_engine: u64,
    colors: WrittenColors,
    tabs: WrittenTabsWithoutTexts,
    programs: WrittenPrograms,
    engines: Vec<WrittenEngine>,
    processes: WrittenProcesses,
    opening: OpeningWithoutTexts,
    ends_with_its_input: bool,
    is_open_to_other_devices: bool,
    reach: WrittenReach,
}

impl From<SharedWithoutTexts> for Shared {
    fn from(shared: SharedWithoutTexts) -> Self {
        Self {
            written_at: shared.written_at,
            number_of_the_holder: shared.number_of_the_holder,
            connections_made: shared.connections_made,
            moments: shared.moments,
            number_of_the_last_engine: shared.number_of_the_last_engine,
            colors: shared.colors,
            tabs: shared.tabs.into(),
            programs: shared.programs,
            engines: shared.engines,
            processes: shared.processes,
            opening: shared.opening.into(),
            ends_with_its_input: shared.ends_with_its_input,
            is_open_to_other_devices: shared.is_open_to_other_devices,
            reach: shared.reach,
            quick_shell: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::moments::Moments;
    use crate::records::{Records, Tab, Texts};
    use crate::serving::handover::form::Form;
    use crate::serving::handover::shared::Shared;
    use crate::tabs::Tabs;

    const WRITTEN_AT: &[u8] = b"\x00";
    const NUMBER_OF_THE_HOLDER: &[u8] = &[1; 16];
    const COUNTS_AND_NO_COLORS: &[u8] = b"\x05\x06\x07\x00\x00";
    const TAB: &[u8] = b"\x01\x00\x01\x0DFix the login\x05/work\x06claude\x00\x00\x01\x02s1\x00";
    const AGENT_THAT_RUNS: &[u8] = b"\x01\x01\x01\x00\x01\x02k9\x0DFix the login\x00\x00";
    const NO_DRAWER: &[u8] = b"\x00";
    const HIGHEST_NUMBERS: &[u8] = b"\x01\x01";
    const NO_PROGRAMS_NO_ENGINES_AND_NO_PROCESSES: &[u8] = b"\x00\x00\x00\x00\x00\x00\x00";
    const RECORDS: &[u8] =
        b"\x01\x01\x01\x00\x01\x0DFix the login\x05/work\x01\x06claude\x00\x01\x02s1\x00";
    const REST_OF_THE_OPENING: &[u8] = b"\x00\x00\x00\x00";
    const END: &[u8] = b"\x01\x00\x00";

    fn state_without_texts() -> Vec<u8> {
        [
            WRITTEN_AT,
            NUMBER_OF_THE_HOLDER,
            COUNTS_AND_NO_COLORS,
            b"\x01",
            TAB,
            AGENT_THAT_RUNS,
            NO_DRAWER,
            HIGHEST_NUMBERS,
            NO_PROGRAMS_NO_ENGINES_AND_NO_PROCESSES,
            RECORDS,
            REST_OF_THE_OPENING,
            END,
        ]
        .concat()
    }

    #[test]
    fn the_tabs_of_a_state_without_texts_have_empty_ones_and_all_that_it_held_of_them() {
        let shared = Shared::of_the_form(Form::WithoutTexts, &state_without_texts()).unwrap();
        assert_eq!(shared.number_of_the_last_engine, 7);
        assert!(shared.ends_with_its_input);
        let records = Records {
            highest_tab_number: 1,
            tabs: vec![Tab {
                number: 1,
                given_name: None,
                name_of_its_title: Some("Fix the login".to_owned()),
                folder: "/work".to_owned(),
                start_command: vec!["claude".to_owned()],
                resume_command: None,
                session: Some("s1".to_owned()),
                texts: Texts::default(),
            }],
            programs: Vec::new(),
        };
        assert_eq!(shared.opening.records, records);
        let tabs = Tabs::handed_on(shared.tabs, Moments::seen_from(Instant::now()));
        assert_eq!(tabs.records(Vec::new()), records);
        assert_eq!(tabs.list()[0].name, "Fix the login");
        assert_eq!(tabs.list()[0].place, "");
    }
}
