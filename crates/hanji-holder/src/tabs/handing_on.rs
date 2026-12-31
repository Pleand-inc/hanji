mod without_reported_sessions;
mod without_texts;

use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Command;
use hanji_protocol::terminal::{End, Status};
use hanji_protocol::viewer::Secret;
use serde::{Deserialize, Serialize};

use super::commands::Plan;
use super::numbers::Numbers;
use super::quick_shell::FOLDER_OF_THE_QUICK_SHELL;
use super::statuses::FinalReport;
use super::tab::{Agent, Drawer, LeftByThePerson, Tab};
use super::table::Tabs;
use super::terminal::{Life, Terminal};
use crate::moments::{Moment, Moments};
use crate::records::Texts;

pub use self::without_reported_sessions::WrittenTabsWithoutReportedSessions;
pub use self::without_texts::WrittenTabsWithoutTexts;

#[derive(Debug, Serialize, Deserialize)]
enum WrittenLife {
    NotStarted,
    Running { since: Moment },
    Ended(End),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WrittenTerminal {
    number: TerminalNumber,
    life: WrittenLife,
}

#[derive(Debug, Serialize, Deserialize)]
struct WrittenAgent {
    terminal: WrittenTerminal,
    secret: Option<Secret>,
    title: String,
    status: Option<Status>,
    final_report: Option<FinalReport>,
}

#[derive(Debug, Serialize, Deserialize)]
struct WrittenDrawer {
    terminal: WrittenTerminal,
    is_open: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct WrittenLeftByThePerson {
    session: Option<String>,
    at: Moment,
}

#[derive(Debug, Serialize, Deserialize)]
struct WrittenTab {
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
    texts: Texts,
    agent_has_reported_its_session: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WrittenTabs {
    in_order: Vec<WrittenTab>,
    highest_of_a_tab: u64,
    highest_of_a_terminal: u64,
}

impl WrittenTerminal {
    fn of(terminal: &Terminal, moments: Moments) -> Self {
        Self {
            number: terminal.number,
            life: match terminal.life {
                Life::NotStarted => WrittenLife::NotStarted,
                Life::Running { since } => WrittenLife::Running {
                    since: moments.written(since),
                },
                Life::Ended(end) => WrittenLife::Ended(end),
            },
        }
    }

    fn read(self, moments: Moments) -> Terminal {
        Terminal {
            life: match self.life {
                WrittenLife::NotStarted => Life::NotStarted,
                WrittenLife::Running { since } => Life::Running {
                    since: moments.read(since),
                },
                WrittenLife::Ended(end) => Life::Ended(end),
            },
            ..Terminal::new(self.number)
        }
    }
}

impl WrittenTab {
    fn of(tab: &Tab, moments: Moments) -> Self {
        Self {
            number: tab.number,
            given_name: tab.given_name.clone(),
            name_of_its_title: tab.name_of_its_title.clone(),
            folder: tab.plan.folder.clone(),
            start: tab.plan.start.clone(),
            resume: tab.plan.resume.clone(),
            session: tab.session.clone(),
            left_by_the_person: tab.left_by_the_person.as_ref().map(|left| {
                WrittenLeftByThePerson {
                    session: left.session.clone(),
                    at: moments.written(left.at),
                }
            }),
            agent: WrittenAgent {
                terminal: WrittenTerminal::of(&tab.agent.terminal, moments),
                secret: tab.agent.secret.clone(),
                title: tab.agent.title.clone(),
                status: tab.agent.status,
                final_report: tab.agent.final_report.clone(),
            },
            drawer: tab.drawer.as_ref().map(|drawer| WrittenDrawer {
                terminal: WrittenTerminal::of(&drawer.terminal, moments),
                is_open: drawer.is_open,
            }),
            texts: tab.texts.clone(),
            agent_has_reported_its_session: tab.agent.has_reported_its_session,
        }
    }

    fn read(self, moments: Moments) -> Tab {
        Tab {
            number: self.number,
            given_name: self.given_name,
            texts: self.texts,
            name_of_its_title: self.name_of_its_title,
            plan: Plan {
                folder: self.folder,
                start: self.start,
                resume: self.resume,
            },
            session: self.session,
            left_by_the_person: self.left_by_the_person.map(|left| LeftByThePerson {
                session: left.session,
                at: moments.read(left.at),
            }),
            agent: Agent {
                terminal: self.agent.terminal.read(moments),
                secret: self.agent.secret,
                title: self.agent.title,
                status: self.agent.status,
                final_report: self.agent.final_report,
                has_reported_its_session: self.agent_has_reported_its_session,
                session_that_holds_nothing_yet: None,
            },
            drawer: self.drawer.map(|drawer| Drawer {
                terminal: drawer.terminal.read(moments),
                is_open: drawer.is_open,
            }),
        }
    }
}

impl Tabs {
    #[must_use]
    pub fn written(&self, moments: Moments) -> WrittenTabs {
        WrittenTabs {
            in_order: self
                .in_order
                .iter()
                .map(|tab| WrittenTab::of(tab, moments))
                .collect(),
            highest_of_a_tab: self.numbers.highest_of_a_tab,
            highest_of_a_terminal: self.numbers.highest_of_a_terminal,
        }
    }

    #[must_use]
    pub fn written_quick_shell(&self, moments: Moments) -> Option<WrittenTerminal> {
        self.quick_shell
            .as_ref()
            .map(|shell| WrittenTerminal::of(shell, moments))
    }

    #[must_use]
    pub fn folder_of(&self, terminal: TerminalNumber) -> Option<&str> {
        if self.quick_terminal() == Some(terminal) {
            return Some(FOLDER_OF_THE_QUICK_SHELL);
        }
        self.in_order
            .iter()
            .find(|tab| {
                tab.agent.terminal.number == terminal
                    || tab
                        .drawer
                        .as_ref()
                        .is_some_and(|drawer| drawer.terminal.number == terminal)
            })
            .map(|tab| tab.plan.folder.as_str())
    }

    #[must_use]
    pub fn handed_on(written: WrittenTabs, moments: Moments) -> Self {
        Self {
            in_order: written
                .in_order
                .into_iter()
                .map(|tab| tab.read(moments))
                .collect(),
            numbers: Numbers {
                highest_of_a_tab: written.highest_of_a_tab,
                highest_of_a_terminal: written.highest_of_a_terminal,
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn beside_the_quick_shell(
        self,
        written: Option<WrittenTerminal>,
        moments: Moments,
    ) -> Self {
        Self {
            quick_shell: written.map(|shell| shell.read(moments)),
            ..self
        }
    }
}
