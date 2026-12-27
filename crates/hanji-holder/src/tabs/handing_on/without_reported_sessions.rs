use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::Command;
use serde::Deserialize;

use super::{WrittenAgent, WrittenDrawer, WrittenLeftByThePerson, WrittenTab, WrittenTabs};
use crate::records::Texts;

#[derive(Debug, Deserialize)]
pub(super) struct WrittenTabWithoutReportedSessions {
    pub number: TabNumber,
    pub given_name: Option<String>,
    pub name_of_its_title: Option<String>,
    pub folder: String,
    pub start: Command,
    pub resume: Option<Command>,
    pub session: Option<String>,
    pub left_by_the_person: Option<WrittenLeftByThePerson>,
    pub agent: WrittenAgent,
    pub drawer: Option<WrittenDrawer>,
    pub texts: Texts,
}

#[derive(Debug, Deserialize)]
pub struct WrittenTabsWithoutReportedSessions {
    in_order: Vec<WrittenTabWithoutReportedSessions>,
    highest_of_a_tab: u64,
    highest_of_a_terminal: u64,
}

impl From<WrittenTabWithoutReportedSessions> for WrittenTab {
    fn from(tab: WrittenTabWithoutReportedSessions) -> Self {
        let its_start_took_the_session_before = tab.resume.is_some();
        Self {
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
            texts: tab.texts,
            agent_has_reported_its_session: its_start_took_the_session_before,
        }
    }
}

impl From<WrittenTabsWithoutReportedSessions> for WrittenTabs {
    fn from(tabs: WrittenTabsWithoutReportedSessions) -> Self {
        Self {
            in_order: tabs.in_order.into_iter().map(WrittenTab::from).collect(),
            highest_of_a_tab: tabs.highest_of_a_tab,
            highest_of_a_terminal: tabs.highest_of_a_terminal,
        }
    }
}
