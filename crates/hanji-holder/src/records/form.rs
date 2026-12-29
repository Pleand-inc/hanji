use std::fmt;
use std::io;

use serde::{Deserialize, Serialize};

const PRESENT_FORM: u32 = 1;

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Records {
    pub highest_tab_number: u64,
    pub tabs: Vec<Tab>,
    pub programs: Vec<Program>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Tab {
    pub number: u64,
    pub given_name: Option<String>,
    pub name_of_its_title: Option<String>,
    pub folder: String,
    pub start_command: Vec<String>,
    pub resume_command: Option<Vec<String>>,
    pub session: Option<String>,
    #[serde(default)]
    pub texts: Texts,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Texts {
    pub asked: Text,
    pub place: Text,
    pub session_of_the_last_request: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Text {
    pub told: String,
    pub of_a_prompt: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Program {
    pub process: u32,
    pub started: String,
    pub agent_of: Option<u64>,
}

#[derive(Debug)]
pub enum Unreadable {
    Refused(io::Error),
    NotRecords(serde_json::Error),
    OfAnotherForm(u32),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(cause) => write!(formatter, "the file was not read: {cause}"),
            Self::NotRecords(cause) => write!(formatter, "the file holds no records: {cause}"),
            Self::OfAnotherForm(form) => {
                write!(
                    formatter,
                    "the records have the form {form}, which is unknown"
                )
            }
        }
    }
}

#[derive(Serialize)]
struct Written {
    form: u32,
    #[serde(flatten)]
    records: Records,
}

#[derive(Deserialize)]
struct Form {
    form: u32,
}

pub(super) fn is_of_the_form(known: u32, bytes: &[u8]) -> Result<(), Unreadable> {
    let Form { form } = serde_json::from_slice(bytes).map_err(Unreadable::NotRecords)?;
    if form == known {
        Ok(())
    } else {
        Err(Unreadable::OfAnotherForm(form))
    }
}

impl Records {
    pub(crate) fn from_bytes(bytes: &[u8]) -> Result<Self, Unreadable> {
        is_of_the_form(PRESENT_FORM, bytes)?;
        serde_json::from_slice(bytes).map_err(Unreadable::NotRecords)
    }

    pub(crate) fn into_bytes(self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(&Written {
            form: PRESENT_FORM,
            records: self,
        })
    }

    pub(crate) fn highest_number_seen(&self) -> u64 {
        self.tabs
            .iter()
            .map(|tab| tab.number)
            .fold(self.highest_tab_number, u64::max)
    }
}
