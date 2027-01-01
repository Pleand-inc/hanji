use hanji_lisp::Data;
use hanji_protocol::deciding_record::record_that_decides;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{BlockedBy, State, Status, StatusRecord, Terminal};

use crate::numbers::data_of;
use crate::pipe::shape::Size;
use crate::pipe::told::Appearance;

const MOST_BYTES_OF_A_TEXT: usize = 1_024;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TerminalOfATab {
    #[default]
    Agent,
    Drawer,
}

impl TerminalOfATab {
    pub const WORDS: [&str; 2] = [":agent", ":drawer"];

    #[must_use]
    pub fn word(self) -> &'static str {
        let [agent, drawer] = Self::WORDS;
        match self {
            Self::Agent => agent,
            Self::Drawer => drawer,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Connection {
    Attached,
    #[default]
    Lost,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Condition {
    Running,
    Ended,
    Off,
}

impl Condition {
    #[must_use]
    pub fn of(state: State, before: Option<Self>) -> Self {
        match state {
            State::NotStarted => Self::Off,
            State::Starting => before.unwrap_or(Self::Off),
            State::Running => Self::Running,
            State::Ended(_) => Self::Ended,
        }
    }

    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Running => ":running",
            Self::Ended => ":ended",
            Self::Off => ":off",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StatusOfATab {
    pub status: Status,
    pub kind: Option<BlockedBy>,
    pub message: Option<String>,
}

impl StatusOfATab {
    #[must_use]
    pub fn decided_by(records: &[StatusRecord]) -> Option<Self> {
        let decides = record_that_decides(records)?;
        Some(Self {
            status: decides.status,
            kind: decides.kind.filter(|_| decides.status == Status::Blocked),
            message: decides.message.clone(),
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ViewedTab {
    pub tab: Tab,
    pub condition: Condition,
    pub status: Option<StatusOfATab>,
    pub is_the_shell_running: bool,
}

impl ViewedTab {
    #[must_use]
    pub fn of(tab: Tab, agent: &Terminal, before: Option<Condition>) -> Self {
        Self {
            condition: Condition::of(agent.state, before),
            status: StatusOfATab::decided_by(&agent.records),
            is_the_shell_running: false,
            tab,
        }
    }

    #[must_use]
    pub fn with_the_shell(self, shell: &Terminal) -> Self {
        Self {
            is_the_shell_running: shell.state == State::Running,
            ..self
        }
    }

    #[must_use]
    pub fn is_seen(&self) -> bool {
        let looking_answers_it =
            self.status
                .as_ref()
                .is_some_and(|held| match (self.condition, held.status) {
                    (_, Status::Done) | (Condition::Ended, Status::Error) => true,
                    (Condition::Running | Condition::Off, Status::Error)
                    | (_, Status::Idle | Status::Working | Status::Blocked) => false,
                });
        looking_answers_it && self.tab.last_report_was_seen
    }

    fn data(&self) -> Data {
        let status = self.status.as_ref();
        table(vec![
            (":id", number(self.tab.number)),
            (":name", text(&self.tab.name)),
            (":folder", text(&self.tab.folder)),
            (":place", text(&self.tab.place)),
            (":condition", word(self.condition.word())),
            (
                ":status",
                or_false(status.map(|held| word(word_of(held.status)))),
            ),
            (
                ":kind",
                or_false(
                    status
                        .and_then(|held| held.kind)
                        .map(|kind| word(word_of_a_kind(kind))),
                ),
            ),
            (":seen", Data::Boolean(self.is_seen())),
            (
                ":message",
                or_false(status.and_then(|held| held.message.as_deref()).map(text)),
            ),
            (":drawer", Data::Boolean(self.tab.drawer_is_open)),
        ])
    }
}

pub(super) const fn word_of(status: Status) -> &'static str {
    match status {
        Status::Idle => ":idle",
        Status::Working => ":working",
        Status::Done => ":done",
        Status::Blocked => ":blocked",
        Status::Error => ":error",
    }
}

pub(super) const fn word_of_a_kind(kind: BlockedBy) -> &'static str {
    match kind {
        BlockedBy::Permission => ":permission",
        BlockedBy::Question => ":question",
        BlockedBy::Auth => ":auth",
    }
}

pub(super) const fn word_of_an_appearance(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Light => ":light",
        Appearance::Dark => ":dark",
    }
}

pub(super) const fn word_of_a_connection(connection: Connection) -> &'static str {
    match connection {
        Connection::Attached => ":attached",
        Connection::Lost => ":lost",
    }
}

pub(super) fn table(entries: Vec<(&str, Data)>) -> Data {
    let entries = entries.into_iter();
    Data::Table(
        entries
            .map(|(name, data)| (name.to_owned(), data))
            .collect(),
    )
}

pub(super) fn word(word: &str) -> Data {
    Data::Symbol(word.to_owned())
}

fn number(tab: TabNumber) -> Data {
    Data::Integer(i64::try_from(tab.0).unwrap_or(i64::MAX))
}

pub(super) fn text(text: &str) -> Data {
    Data::Text(cut(text).to_owned())
}

fn cut(text: &str) -> &str {
    text.get(..text.floor_char_boundary(MOST_BYTES_OF_A_TEXT))
        .unwrap_or_default()
}

pub(super) fn or_false(data: Option<Data>) -> Data {
    data.unwrap_or(Data::Boolean(false))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shown {
    #[default]
    Terminals,
    Settings,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct View {
    pub tabs: Vec<ViewedTab>,
    pub selected: Option<TabNumber>,
    pub focus: TerminalOfATab,
    pub size: Size,
    pub is_active: bool,
    pub appearance: Appearance,
    pub connection: Connection,
    pub device: String,
    pub font_size: f32,
    pub used_folders: Vec<String>,
    pub shows_another_computer: bool,
    pub folder_of_the_configuration: String,
    pub first_file: String,
    pub is_the_quick_terminal: bool,
    pub shown: Shown,
}

impl View {
    #[must_use]
    pub fn tab(&self, number: TabNumber) -> Option<&ViewedTab> {
        self.tabs.iter().find(|held| held.tab.number == number)
    }

    #[must_use]
    pub fn shown_tab(&self) -> Option<&ViewedTab> {
        self.tab(self.selected?)
    }

    #[must_use]
    pub fn is_the_drawer_open(&self) -> bool {
        self.shown_tab().is_some_and(|held| held.tab.drawer_is_open)
    }

    #[must_use]
    pub fn data(&self) -> Data {
        table(vec![
            (
                ":tabs",
                Data::List(self.tabs.iter().map(ViewedTab::data).collect()),
            ),
            (":selected", or_false(self.selected.map(number))),
            (":focus", word(self.focus.word())),
            (
                ":window",
                table(vec![
                    (":width", data_of(self.size.width)),
                    (":height", data_of(self.size.height)),
                    (":focused", Data::Boolean(self.is_active)),
                ]),
            ),
            (":appearance", word(word_of_an_appearance(self.appearance))),
            (":connection", word(word_of_a_connection(self.connection))),
            (":device", text(&self.device)),
            (":font-size", data_of(self.font_size)),
            (":first-file", text(&self.first_file)),
            (":settings", Data::Boolean(self.shown == Shown::Settings)),
        ])
    }
}
