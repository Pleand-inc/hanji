use hanji_engine::terminal::{Rgb, ViewerColors};
use hanji_protocol::first::BYTES_OF_THE_NUMBER_OF_A_HOLDER;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::StatusRecord;
use serde::{Deserialize, Serialize};

use super::form::Form;
use super::without_reported_sessions::SharedWithoutReportedSessions;
use super::without_texts::SharedWithoutTexts;
use crate::moments::{Moment, Moments, WrittenAt};
use crate::programs::{Room, WrittenPrograms};
use crate::records::Opening;
use crate::serving::awake::Want;
use crate::serving::engine::Engine;
use crate::serving::handing_the_reach_on::WrittenReach;
use crate::serving::holder::Holder;
use crate::serving::kept_engine::{Held, KeptEngine, Mark};
use crate::serving::processes::WrittenProcesses;
use crate::tabs::WrittenTabs;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct WrittenColor {
    red: u8,
    green: u8,
    blue: u8,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WrittenColors {
    text: Option<WrittenColor>,
    background: Option<WrittenColor>,
}

#[derive(Debug, Serialize, Deserialize)]
struct WrittenHold {
    number: u64,
    until: Moment,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WrittenEngine {
    pub terminal: TerminalNumber,
    number: u64,
    count_of_its_changes: u64,
    room: Room,
    held: Option<WrittenHold>,
    failed_at: Option<Moment>,
    title: String,
    records: Vec<StatusRecord>,
    copied: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Shared {
    pub written_at: WrittenAt,
    pub number_of_the_holder: [u8; BYTES_OF_THE_NUMBER_OF_A_HOLDER],
    pub connections_made: u64,
    pub moments: u64,
    pub number_of_the_last_engine: u64,
    pub colors: WrittenColors,
    pub tabs: WrittenTabs,
    pub programs: WrittenPrograms,
    pub engines: Vec<WrittenEngine>,
    pub processes: WrittenProcesses,
    pub opening: Opening,
    pub ends_with_its_input: bool,
    pub is_open_to_other_devices: bool,
    pub reach: WrittenReach,
}

impl From<ViewerColors> for WrittenColors {
    fn from(colors: ViewerColors) -> Self {
        let written = |color: Rgb| WrittenColor {
            red: color.red,
            green: color.green,
            blue: color.blue,
        };
        Self {
            text: colors.text.map(written),
            background: colors.background.map(written),
        }
    }
}

impl From<WrittenColors> for ViewerColors {
    fn from(colors: WrittenColors) -> Self {
        let read = |color: WrittenColor| Rgb {
            red: color.red,
            green: color.green,
            blue: color.blue,
        };
        Self {
            text: colors.text.map(read),
            background: colors.background.map(read),
        }
    }
}

impl WrittenEngine {
    fn of<E>((terminal, engine): (&TerminalNumber, &KeptEngine<E>), moments: Moments) -> Self {
        Self {
            terminal: *terminal,
            number: engine.mark.engine,
            count_of_its_changes: engine.mark.count,
            room: engine.room,
            held: engine.held.map(|held| WrittenHold {
                number: held.number,
                until: moments.written(held.until),
            }),
            failed_at: engine.failed_at.map(|moment| moments.written(moment)),
            title: engine.title.clone(),
            records: engine.records.clone(),
            copied: engine.copied.clone(),
        }
    }

    pub fn read<E>(self, engine: Option<E>, moments: Moments) -> KeptEngine<E> {
        KeptEngine {
            engine,
            mark: Mark {
                engine: self.number,
                count: self.count_of_its_changes,
            },
            room: self.room,
            held: self.held.map(|held| Held {
                number: held.number,
                until: moments.read(held.until),
            }),
            lacks_memory_until: None,
            failed_at: self.failed_at.map(|moment| moments.read(moment)),
            title: self.title,
            records: self.records,
            copied: self.copied,
        }
    }
}

impl Shared {
    pub fn of_the_form(form: Form, bytes: &[u8]) -> postcard::Result<Self> {
        match form {
            Form::WithoutTexts => {
                let shared: SharedWithoutTexts = postcard::from_bytes(bytes)?;
                Ok(shared.into())
            }
            Form::WithoutReportedSessions => {
                let shared: SharedWithoutReportedSessions = postcard::from_bytes(bytes)?;
                Ok(shared.into())
            }
            Form::Present => postcard::from_bytes(bytes),
        }
    }

    pub fn to_bytes(&self) -> postcard::Result<Vec<u8>> {
        postcard::to_allocvec(self)
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn what_all_terminals_share(&self) -> Shared {
        let moments = Moments::seen_from((self.clock)());
        Shared {
            written_at: WrittenAt::now(),
            number_of_the_holder: self.number.0,
            connections_made: self.connections_made,
            moments: self.moments,
            number_of_the_last_engine: self.terminals.number_of_the_last_engine,
            colors: self.terminals.colors.into(),
            tabs: self.tabs.written(moments),
            programs: self.programs.written(moments),
            engines: self
                .terminals
                .in_place
                .iter()
                .map(|engine| WrittenEngine::of(engine, moments))
                .collect(),
            processes: self.processes.written(),
            opening: self.keeping.as_an_opening(),
            ends_with_its_input: self.input_of_its_life.is_some(),
            is_open_to_other_devices: self.awake.is_wanted_for(Want::ItIsOpenToOtherDevices),
            reach: self.what_the_reach_keeps(),
        }
    }
}
