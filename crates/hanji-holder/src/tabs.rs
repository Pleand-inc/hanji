mod characters;
mod commands;
#[cfg(unix)]
mod handing_on;
mod happenings;
mod keeping;
mod looks;
mod names;
mod numbers;
mod quick_shell;
mod reaction;
mod reports;
mod requests;
mod sessions;
mod starts;
mod statuses;
mod symbols;
mod tab;
mod table;
mod terminal;
mod texts;
mod texts_from_outside;

#[cfg(unix)]
pub use handing_on::{WrittenTabs, WrittenTerminal};
#[cfg(unix)]
pub(crate) use handing_on::{WrittenTabsWithoutReportedSessions, WrittenTabsWithoutTexts};
pub use reaction::{Act, Answered, ConnectionNumber, Reaction, Saving, Sent};
pub(crate) use sessions::is_a_session;
pub use starts::StartFailure;
pub use table::Tabs;
pub(crate) use texts::{what_is_kept_of, what_is_sent_of_the_folder};
