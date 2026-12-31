use hanji_protocol::first::BYTES_OF_THE_NUMBER_OF_A_HOLDER;
use serde::Deserialize;

use super::shared::{Shared, WrittenColors, WrittenEngine};
use crate::moments::WrittenAt;
use crate::programs::WrittenPrograms;
use crate::records::Opening;
use crate::serving::handing_the_reach_on::WrittenReach;
use crate::serving::processes::WrittenProcesses;
use crate::tabs::WrittenTabsWithoutReportedSessions;

#[derive(Debug, Deserialize)]
pub struct SharedWithoutReportedSessions {
    written_at: WrittenAt,
    number_of_the_holder: [u8; BYTES_OF_THE_NUMBER_OF_A_HOLDER],
    connections_made: u64,
    moments: u64,
    number_of_the_last_engine: u64,
    colors: WrittenColors,
    tabs: WrittenTabsWithoutReportedSessions,
    programs: WrittenPrograms,
    engines: Vec<WrittenEngine>,
    processes: WrittenProcesses,
    opening: Opening,
    ends_with_its_input: bool,
    is_open_to_other_devices: bool,
    reach: WrittenReach,
}

impl From<SharedWithoutReportedSessions> for Shared {
    fn from(shared: SharedWithoutReportedSessions) -> Self {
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
            opening: shared.opening,
            ends_with_its_input: shared.ends_with_its_input,
            is_open_to_other_devices: shared.is_open_to_other_devices,
            reach: shared.reach,
            quick_shell: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Instant;

    use hanji_protocol::answer::Refusal;
    use hanji_protocol::numbers::{RequestNumber, TerminalNumber};
    use hanji_protocol::viewer::{Prompt, Secret, Session};

    use crate::moments::Moments;
    use crate::serving::handover::form::Form;
    use crate::serving::handover::shared::Shared;
    use crate::tabs::{ConnectionNumber, Sent, Tabs};

    const WRITTEN_AT: &[u8] = b"\x00";
    const NUMBER_OF_THE_HOLDER: &[u8] = &[1; 16];
    const COUNTS_AND_NO_COLORS: &[u8] = b"\x05\x06\x07\x00\x00";
    const TAB_THAT_CAN_RESUME: &[u8] =
        b"\x01\x00\x00\x05/work\x06claude\x00\x01\x06claude\x01\x09{session}\x01\x02s1\x00";
    const ITS_IDLE_AGENT: &[u8] = b"\x01\x01\x01\x00\x01\x02k1\x00\x01\x00\x00";
    const TAB_THAT_CANNOT: &[u8] = b"\x02\x00\x00\x05/work\x06claude\x00\x00\x01\x02s2\x00";
    const IDLE_AGENT_OF_THE_OTHER: &[u8] = b"\x02\x01\x01\x00\x01\x02k2\x00\x01\x00\x00";
    const NO_DRAWER_AND_NO_TEXTS: &[u8] = b"\x00\x00\x00\x00\x00\x00";
    const HIGHEST_NUMBERS: &[u8] = b"\x02\x02";
    const NO_PROGRAMS_NO_ENGINES_AND_NO_PROCESSES: &[u8] = b"\x00\x00\x00\x00\x00\x00\x00";
    const OPENING_WITHOUT_TABS: &[u8] = b"\x02\x00\x00\x00\x00\x00\x00";
    const END: &[u8] = b"\x01\x00\x00";

    fn state_of_the_version_0_2_0() -> Vec<u8> {
        [
            WRITTEN_AT,
            NUMBER_OF_THE_HOLDER,
            COUNTS_AND_NO_COLORS,
            b"\x02",
            TAB_THAT_CAN_RESUME,
            ITS_IDLE_AGENT,
            NO_DRAWER_AND_NO_TEXTS,
            TAB_THAT_CANNOT,
            IDLE_AGENT_OF_THE_OTHER,
            NO_DRAWER_AND_NO_TEXTS,
            HIGHEST_NUMBERS,
            NO_PROGRAMS_NO_ENGINES_AND_NO_PROCESSES,
            OPENING_WITHOUT_TABS,
            END,
        ]
        .concat()
    }

    #[test]
    fn a_tab_of_the_version_0_2_0_that_cannot_resume_takes_a_text_after_its_agent_reports_again() {
        let state = state_of_the_version_0_2_0();
        let shared = Shared::of_the_form(Form::WithoutReportedSessions, &state).unwrap();
        assert!(shared.ends_with_its_input);
        let mut tabs = Tabs::handed_on(shared.tabs, Moments::seen_from(Instant::now()));
        assert_eq!(
            tabs.terminal_that_takes_a_text_for("s1"),
            Ok(TerminalNumber(1))
        );
        assert_eq!(
            tabs.terminal_that_takes_a_text_for("s2"),
            Err(Refusal::SessionUnknown)
        );
        let message = Session {
            request: RequestNumber(1),
            secret: Secret::new("k2".to_owned()),
            session: "s2".to_owned(),
            prompt: Some(Prompt {
                text: String::new(),
                folder: None,
            }),
        };
        let by = ConnectionNumber(1);
        let reaction = tabs.session_is(Sent { by, message }, Path::new("/Users/person"));
        assert_eq!(reaction.answers.len(), 1);
        assert_eq!(
            tabs.terminal_that_takes_a_text_for("s2"),
            Ok(TerminalNumber(2))
        );
    }
}
