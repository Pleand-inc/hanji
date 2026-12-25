use serde::Deserialize;

use crate::records::content::Standing;
use crate::records::form::{Program, Records, Tab, Texts};
use crate::records::keeping::Opening;

#[derive(Debug, Deserialize)]
struct TabWithoutTexts {
    number: u64,
    given_name: Option<String>,
    name_of_its_title: Option<String>,
    folder: String,
    start_command: Vec<String>,
    resume_command: Option<Vec<String>>,
    session: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RecordsWithoutTexts {
    highest_tab_number: u64,
    tabs: Vec<TabWithoutTexts>,
    programs: Vec<Program>,
}

#[derive(Debug, Deserialize)]
pub struct OpeningWithoutTexts {
    records: RecordsWithoutTexts,
    trust: Vec<u8>,
    tabs_stand: Standing,
    trust_stands: Standing,
    set_aside: Option<String>,
}

impl From<TabWithoutTexts> for Tab {
    fn from(tab: TabWithoutTexts) -> Self {
        Self {
            number: tab.number,
            given_name: tab.given_name,
            name_of_its_title: tab.name_of_its_title,
            folder: tab.folder,
            start_command: tab.start_command,
            resume_command: tab.resume_command,
            session: tab.session,
            texts: Texts::default(),
        }
    }
}

impl From<RecordsWithoutTexts> for Records {
    fn from(records: RecordsWithoutTexts) -> Self {
        Self {
            highest_tab_number: records.highest_tab_number,
            tabs: records.tabs.into_iter().map(Tab::from).collect(),
            programs: records.programs,
        }
    }
}

impl From<OpeningWithoutTexts> for Opening {
    fn from(opening: OpeningWithoutTexts) -> Self {
        Self {
            records: opening.records.into(),
            trust: opening.trust,
            tabs_stand: opening.tabs_stand,
            trust_stands: opening.trust_stands,
            set_aside: opening.set_aside,
        }
    }
}
