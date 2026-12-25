use std::fmt;

use hanji_app::configuration::names::PartName;

use crate::catalogue::NoCatalogue;
use crate::default_configuration::NotLoaded;
use crate::entry::Entry;
use crate::entry_fault::EntryFault;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shared {
    Number,
    KoreanName,
    Function,
}

#[derive(Debug)]
pub enum Fault {
    NoCatalogue(NoCatalogue),
    NotLoaded(NotLoaded),
    InAnEntry {
        entry: Entry,
        fault: EntryFault,
    },
    InTwoEntries {
        entries: [Entry; 2],
        shared: Shared,
        value: String,
    },
    PartOfNoEntry {
        part: PartName,
        functions: Vec<String>,
    },
    ExampleOfNoEntry(String),
    TokenOfNoEntry(String),
}

impl fmt::Display for Shared {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Number => "number",
            Self::KoreanName => "Korean name",
            Self::Function => "function",
        })
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCatalogue(cause) => write!(formatter, "{cause}"),
            Self::NotLoaded(cause) => write!(formatter, "{cause}"),
            Self::InAnEntry { entry, fault } => write!(formatter, "{entry}: {fault}"),
            Self::InTwoEntries {
                entries: [first, second],
                shared,
                value,
            } => write!(
                formatter,
                "{first} and {second} have the {shared} `{value}`"
            ),
            Self::PartOfNoEntry { part, functions } if functions.is_empty() => write!(
                formatter,
                "the part `{}` is set to a function without a name",
                part.word()
            ),
            Self::PartOfNoEntry { part, functions } => write!(
                formatter,
                "the part `{}` is set to `{}`, the function of no entry",
                part.word(),
                functions.join("`, `")
            ),
            Self::ExampleOfNoEntry(example) => {
                write!(formatter, "no entry names the example `{example}`")
            }
            Self::TokenOfNoEntry(token) => {
                write!(formatter, "no entry is that of the token `{token}`")
            }
        }
    }
}
