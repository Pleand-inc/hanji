use std::io;

use hanji_lisp::Data;
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Command;

use crate::definitions::Order;
use crate::expression::EndedExpression;
use crate::menu::MenuEntry;
use crate::moments::Moment;
use crate::sentences::told_by_a_function;
use crate::view::TerminalOfATab;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct QuestionNumber(pub u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FolderSource {
    TheConfiguration,
    TheCall,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CameFrom {
    AClick,
    TheMenuBar,
    Elsewhere,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TabRequest {
    Open {
        folder: String,
        folder_source: FolderSource,
        start: Command,
        resume: Option<Command>,
    },
    Close {
        tab: TabNumber,
        is_confirmed: bool,
    },
    Move {
        tab: TabNumber,
        place_from_1: u32,
    },
    Name {
        tab: TabNumber,
        name: String,
    },
    OpenDrawer(TabNumber),
    CloseDrawer(TabNumber),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum OnceTheFolderIsReady {
    OpensTheFirstFile,
    AsksForATab(TabRequest),
}

#[derive(Clone, PartialEq, Debug)]
pub enum FolderRequest {
    Keep { option: String, value: Data },
    StartIn(String),
    MakeReady(OnceTheFolderIsReady),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotKept {
    NotSaved(io::ErrorKind),
    NotRead,
}

impl NotKept {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::NotSaved(_) => "not-saved",
            Self::NotRead => "not-read",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Request {
    OfTheHolder(TabRequest),
    OfTheFolder(FolderRequest),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Typed {
    Text(String),
    Enter,
}

#[must_use]
pub fn typed(text: &str) -> Vec<Typed> {
    let mut pieces = Vec::new();
    for (place, line) in text.replace("\r\n", "\n").split(['\n', '\r']).enumerate() {
        if place > 0 {
            pieces.push(Typed::Enter);
        }
        if !line.is_empty() {
            pieces.push(Typed::Text(line.to_owned()));
        }
    }
    pieces
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndOfTheRows {
    Start,
    End,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    ShowTheTab(TabNumber),
    ShowTheNewTab(TabNumber),
    StartIn {
        folder: String,
        is_kept: bool,
    },
    GiveTheKeysTo(TerminalOfATab),
    Copy,
    Paste,
    ScrollBy(i64),
    ScrollTo(EndOfTheRows),
    SetTheSizeOfTheFont(f32),
    GoBackToTheDescribedSize,
    EditTheNameOf(TabNumber),
    OpenTheFindBar,
    OpenOrCloseTheCommandPalette,
    OpenOrCloseTheSettings,
    CloseTheSettings,
    OpenTheFirstFile,
    CloseTheWindow,
    ShowOrHideTheQuickTerminal,
    Type {
        terminal: TerminalNumber,
        pieces: Vec<Typed>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LastingNotice {
    ConfigurationFailed,
    PartFailed,
    LinesLeftOut,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Notice {
    Happened(String),
    NoTabWasOpened(String),
    Lasts(LastingNotice, String),
    Ended(LastingNotice),
}

impl Notice {
    #[must_use]
    pub fn of_a_function(self, moment: Moment) -> Self {
        match self {
            Self::Happened(text) => Self::Happened(told_by_a_function(moment, &text)),
            Self::NoTabWasOpened(text) => Self::NoTabWasOpened(told_by_a_function(moment, &text)),
            Self::Lasts(..) | Self::Ended(_) => self,
        }
    }

    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Happened(text) | Self::NoTabWasOpened(text) | Self::Lasts(_, text) => Some(text),
            Self::Ended(_) => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    User,
    Copy,
    Default,
}

impl Origin {
    #[must_use]
    pub const fn is_of_the_person(self) -> bool {
        match self {
            Self::User | Self::Copy => true,
            Self::Default => false,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Effect {
    Ask {
        question: QuestionNumber,
        request: TabRequest,
    },
    AskTheFolder {
        question: QuestionNumber,
        request: FolderRequest,
    },
    Do(Act),
    DoInAMoment(Act),
    OpenAMenu {
        entries: Vec<MenuEntry>,
        came_from: CameFrom,
    },
    OpenTheFolderPanel {
        text: String,
        order: Order,
    },
    OpenTheMenuOfTheFonts {
        order: Order,
        came_from: CameFrom,
    },
    Tell(Notice),
    TheExpressionEnded(Box<EndedExpression>),
    Log(String),
    ReadTheConfigurationAgain,
    LetTheOtherWindowReadIt,
    CameIntoForce {
        origin: Origin,
        files: Vec<(String, Vec<u8>)>,
    },
}

impl Effect {
    #[must_use]
    pub const fn waits_for_the_person(&self) -> bool {
        match self {
            Self::OpenAMenu { .. }
            | Self::OpenTheFolderPanel { .. }
            | Self::OpenTheMenuOfTheFonts { .. } => true,
            Self::Ask { .. }
            | Self::AskTheFolder { .. }
            | Self::Do(_)
            | Self::DoInAMoment(_)
            | Self::Tell(_)
            | Self::TheExpressionEnded(_)
            | Self::Log(_)
            | Self::ReadTheConfigurationAgain
            | Self::LetTheOtherWindowReadIt
            | Self::CameIntoForce { .. } => false,
        }
    }
}
