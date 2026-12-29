use std::fmt;

use serde::{Deserialize, Serialize};

use crate::body::{field_at_the_start, last_bytes, nothing_is_left, read, written};
use crate::fault::{Fault, NotWritten};
use crate::frame::kind_and_body;
use crate::kind::KindFromViewer;
use crate::numbers::{Numbering, RequestNumber, Room, SequenceNumber, TabNumber, TerminalNumber};
use crate::purpose::Purpose;
use crate::tabs::ChangeTabs;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Start {
    pub request: RequestNumber,
    pub terminal: TerminalNumber,
    pub room: Room,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Shown {
    pub terminal: TerminalNumber,
    pub room: Room,
    pub since: Option<SequenceNumber>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Show {
    pub request: RequestNumber,
    pub terminals: Vec<Shown>,
}

pub const MOST_SHOWN: usize = 8;

const MOST_TERMINALS_THAT_A_READING_KEEPS: usize = MOST_SHOWN + 1;

impl Show {
    fn read(body: &[u8]) -> Result<Self, Fault> {
        let ((request, count), mut rest) = field_at_the_start::<(_, usize)>(body)?;
        let mut terminals = Vec::new();
        for _ in 0..count {
            let shown;
            (shown, rest) = field_at_the_start(rest)?;
            if terminals.len() < MOST_TERMINALS_THAT_A_READING_KEEPS {
                terminals.push(shown);
            }
        }
        nothing_is_left(rest)?;
        Ok(Self { request, terminals })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Looking {
    pub tab: Option<TabNumber>,
    pub is_in_front: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NewRoom {
    pub terminal: TerminalNumber,
    pub room: Room,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum InputSource {
    Typed,
    Report,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Input {
    pub terminal: TerminalNumber,
    pub source: InputSource,
    pub known_refusals_with_input_full: u64,
    pub bytes: Vec<u8>,
}

impl Input {
    fn read(body: &[u8]) -> Result<Self, Fault> {
        let ((terminal, source, known_refusals_with_input_full), rest) = field_at_the_start(body)?;
        Ok(Self {
            terminal,
            source,
            known_refusals_with_input_full,
            bytes: last_bytes(rest)?,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Taken {
    pub terminal: TerminalNumber,
    pub sequence: SequenceNumber,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ReadHistory {
    pub request: RequestNumber,
    pub terminal: TerminalNumber,
    pub numbering: Numbering,
    pub first_row: u64,
    pub count: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Colours {
    pub text: Rgb,
    pub background: Rgb,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OpenQuickTerminal {
    pub request: RequestNumber,
    pub room: Room,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secret(String);

impl Secret {
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret")
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Prompt {
    pub text: String,
    pub folder: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Session {
    pub request: RequestNumber,
    pub secret: Secret,
    pub session: String,
    pub prompt: Option<Prompt>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Tell {
    pub request: RequestNumber,
    pub secret: Secret,
    pub asked: Option<String>,
    pub place: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SendText {
    pub request: RequestNumber,
    pub session: String,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StartResult {
    Runs,
    FolderMissing,
    CommandMissing,
    ShellNotStarted,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StartReport {
    pub request: RequestNumber,
    pub secret: Secret,
    pub result: StartResult,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromViewer {
    ChangeTabs(ChangeTabs),
    Start(Start),
    Show(Show),
    Looking(Looking),
    Size(NewRoom),
    Input(Input),
    Taken(Taken),
    ReadHistory(ReadHistory),
    Colours(Colours),
    OpenQuickTerminal(OpenQuickTerminal),
    Session(Session),
    Tell(Tell),
    SendText(SendText),
    StartReport(StartReport),
}

impl FromViewer {
    pub fn under(self, version: u16) -> Result<Self, Fault> {
        let kind = self.kind();
        if kind.is_spoken_in(version) {
            Ok(self)
        } else {
            Err(Fault::UnknownKind(kind.byte()))
        }
    }

    pub fn read(message: &[u8], purpose: Purpose) -> Result<Self, Fault> {
        let (byte, body) = kind_and_body(message)?;
        let kind = KindFromViewer::of(byte).ok_or(Fault::UnknownKind(byte))?;
        if !purpose.takes(kind) {
            return Err(Fault::OfAnotherPurpose(kind));
        }
        match kind {
            KindFromViewer::ChangeTabs => ChangeTabs::read(body).map(Self::ChangeTabs),
            KindFromViewer::Start => read(body).map(Self::Start),
            KindFromViewer::Show => Show::read(body).map(Self::Show),
            KindFromViewer::Looking => read(body).map(Self::Looking),
            KindFromViewer::Size => read(body).map(Self::Size),
            KindFromViewer::Input => Input::read(body).map(Self::Input),
            KindFromViewer::Taken => read(body).map(Self::Taken),
            KindFromViewer::ReadHistory => read(body).map(Self::ReadHistory),
            KindFromViewer::Colours => read(body).map(Self::Colours),
            KindFromViewer::OpenQuickTerminal => read(body).map(Self::OpenQuickTerminal),
            KindFromViewer::Session => read(body).map(Self::Session),
            KindFromViewer::Tell => read(body).map(Self::Tell),
            KindFromViewer::SendText => read(body).map(Self::SendText),
            KindFromViewer::StartReport => read(body).map(Self::StartReport),
        }
    }

    #[must_use]
    pub const fn kind(&self) -> KindFromViewer {
        match self {
            Self::ChangeTabs(_) => KindFromViewer::ChangeTabs,
            Self::Start(_) => KindFromViewer::Start,
            Self::Show(_) => KindFromViewer::Show,
            Self::Looking(_) => KindFromViewer::Looking,
            Self::Size(_) => KindFromViewer::Size,
            Self::Input(_) => KindFromViewer::Input,
            Self::Taken(_) => KindFromViewer::Taken,
            Self::ReadHistory(_) => KindFromViewer::ReadHistory,
            Self::Colours(_) => KindFromViewer::Colours,
            Self::OpenQuickTerminal(_) => KindFromViewer::OpenQuickTerminal,
            Self::Session(_) => KindFromViewer::Session,
            Self::Tell(_) => KindFromViewer::Tell,
            Self::SendText(_) => KindFromViewer::SendText,
            Self::StartReport(_) => KindFromViewer::StartReport,
        }
    }

    #[must_use]
    pub const fn request(&self) -> Option<RequestNumber> {
        match self {
            Self::ChangeTabs(message) => Some(message.request),
            Self::Start(message) => Some(message.request),
            Self::Show(message) => Some(message.request),
            Self::ReadHistory(message) => Some(message.request),
            Self::OpenQuickTerminal(message) => Some(message.request),
            Self::Session(message) => Some(message.request),
            Self::Tell(message) => Some(message.request),
            Self::SendText(message) => Some(message.request),
            Self::StartReport(message) => Some(message.request),
            Self::Looking(_)
            | Self::Size(_)
            | Self::Input(_)
            | Self::Taken(_)
            | Self::Colours(_) => None,
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        let kind = self.kind().byte();
        match self {
            Self::ChangeTabs(body) => written(kind, body),
            Self::Start(body) => written(kind, body),
            Self::Show(body) => written(kind, body),
            Self::Looking(body) => written(kind, body),
            Self::Size(body) => written(kind, body),
            Self::Input(body) => written(kind, body),
            Self::Taken(body) => written(kind, body),
            Self::ReadHistory(body) => written(kind, body),
            Self::Colours(body) => written(kind, body),
            Self::OpenQuickTerminal(body) => written(kind, body),
            Self::Session(body) => written(kind, body),
            Self::Tell(body) => written(kind, body),
            Self::SendText(body) => written(kind, body),
            Self::StartReport(body) => written(kind, body),
        }
    }
}
