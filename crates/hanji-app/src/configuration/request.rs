use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Command;

use crate::configuration::definitions::Order;
use crate::configuration::menu::MenuEntry;
use crate::configuration::view::TerminalOfATab;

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
    GiveTheKeysTo(TerminalOfATab),
    Copy,
    Paste,
    ScrollBy(i64),
    ScrollTo(EndOfTheRows),
    SetTheSizeOfTheFont(f32),
    EditTheNameOf(TabNumber),
    OpenTheFindBar,
    CloseTheWindow,
    Type {
        terminal: TerminalNumber,
        pieces: Vec<Typed>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LastingNotice {
    ConfigurationFailed,
    PartFailed,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Notice {
    Happened(String),
    Lasts(LastingNotice, String),
    Ended(LastingNotice),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    User,
    Copy,
    Default,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Effect {
    Ask {
        question: QuestionNumber,
        request: TabRequest,
    },
    Do(Act),
    OpenAMenu {
        entries: Vec<MenuEntry>,
        came_from: CameFrom,
    },
    OpenTheFolderPanel {
        text: String,
        order: Order,
    },
    Tell(Notice),
    Log(String),
    ReadTheConfigurationAgain,
    CameIntoForce {
        origin: Origin,
        files: Vec<(String, Vec<u8>)>,
    },
}
