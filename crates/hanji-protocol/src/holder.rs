use serde::{Deserialize, Serialize};

use crate::answer::{Answer, InputRefused, Records, SizeRefused};
use crate::body::{read, written};
use crate::closing::Closing;
use crate::fault::{Fault, NotWritten};
use crate::first::FirstAnswer;
use crate::frame::kind_and_body;
use crate::kind::{
    ANSWER, BELL, CLIPBOARD, CLOSING, FIRST_ANSWER, HISTORY, INPUT_REFUSED, RECORDS, SCREEN,
    SIZE_REFUSED, TABS, TERMINAL, TERMINAL_IN_A_DISTRIBUTION,
};
use crate::numbers::TerminalNumber;
use crate::screen::{History, Screen};
use crate::tabs::Tab;
use crate::terminal::{Terminal, TerminalInADistribution};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Clipboard {
    pub terminal: TerminalNumber,
    pub text: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromHolder {
    FirstAnswer(FirstAnswer),
    Tabs(Vec<Tab>),
    Terminal(Terminal),
    TerminalInADistribution(TerminalInADistribution),
    Bell(TerminalNumber),
    Clipboard(Clipboard),
    Screen(Screen),
    History(History),
    Answer(Answer),
    InputRefused(InputRefused),
    SizeRefused(SizeRefused),
    Records(Records),
    Closing(Closing),
}

impl FromHolder {
    pub fn read(message: &[u8]) -> Result<Self, Fault> {
        let (kind, body) = kind_and_body(message)?;
        match kind {
            FIRST_ANSWER => FirstAnswer::read(body).map(Self::FirstAnswer),
            TABS => read(body).map(Self::Tabs),
            TERMINAL => read(body).map(Self::Terminal),
            TERMINAL_IN_A_DISTRIBUTION => read(body).map(Self::TerminalInADistribution),
            BELL => read(body).map(Self::Bell),
            CLIPBOARD => read(body).map(Self::Clipboard),
            SCREEN => read(body).map(Self::Screen),
            HISTORY => read(body).map(Self::History),
            ANSWER => read(body).map(Self::Answer),
            INPUT_REFUSED => read(body).map(Self::InputRefused),
            SIZE_REFUSED => read(body).map(Self::SizeRefused),
            RECORDS => read(body).map(Self::Records),
            CLOSING => Closing::read(body).map(Self::Closing),
            other => Err(Fault::UnknownKind(other)),
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        match self {
            Self::FirstAnswer(answer) => answer.to_bytes(),
            Self::Tabs(body) => written(TABS, body),
            Self::Terminal(body) => written(TERMINAL, body),
            Self::TerminalInADistribution(body) => written(TERMINAL_IN_A_DISTRIBUTION, body),
            Self::Bell(body) => written(BELL, body),
            Self::Clipboard(body) => written(CLIPBOARD, body),
            Self::Screen(body) => written(SCREEN, body),
            Self::History(body) => written(HISTORY, body),
            Self::Answer(body) => written(ANSWER, body),
            Self::InputRefused(body) => written(INPUT_REFUSED, body),
            Self::SizeRefused(body) => written(SIZE_REFUSED, body),
            Self::Records(body) => written(RECORDS, body),
            Self::Closing(closing) => closing.to_bytes(),
        }
    }
}
