use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::Command;
use serde::Deserialize;

use super::without_reported_sessions::WrittenTabWithoutReportedSessions;
use super::{WrittenAgent, WrittenDrawer, WrittenLeftByThePerson, WrittenTab, WrittenTabs};
use crate::records::Texts;

#[derive(Debug, Deserialize)]
struct WrittenTabWithoutTexts {
    number: TabNumber,
    given_name: Option<String>,
    name_of_its_title: Option<String>,
    folder: String,
    start: Command,
    resume: Option<Command>,
    session: Option<String>,
    left_by_the_person: Option<WrittenLeftByThePerson>,
    agent: WrittenAgent,
    drawer: Option<WrittenDrawer>,
}

#[derive(Debug, Deserialize)]
pub struct WrittenTabsWithoutTexts {
    in_order: Vec<WrittenTabWithoutTexts>,
    highest_of_a_tab: u64,
    highest_of_a_terminal: u64,
}

impl From<WrittenTabWithoutTexts> for WrittenTab {
    fn from(tab: WrittenTabWithoutTexts) -> Self {
        WrittenTabWithoutReportedSessions {
            number: tab.number,
            given_name: tab.given_name,
            name_of_its_title: tab.name_of_its_title,
            folder: tab.folder,
            start: tab.start,
            resume: tab.resume,
            session: tab.session,
            left_by_the_person: tab.left_by_the_person,
            agent: tab.agent,
            drawer: tab.drawer,
            texts: Texts::default(),
        }
        .into()
    }
}

impl From<WrittenTabsWithoutTexts> for WrittenTabs {
    fn from(tabs: WrittenTabsWithoutTexts) -> Self {
        Self {
            in_order: tabs.in_order.into_iter().map(WrittenTab::from).collect(),
            highest_of_a_tab: tabs.highest_of_a_tab,
            highest_of_a_terminal: tabs.highest_of_a_terminal,
        }
    }
}
