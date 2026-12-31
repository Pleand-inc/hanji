pub const FIRST_MESSAGE: u8 = 1;

const CHANGE_TABS: u8 = 2;
const START: u8 = 3;
const SHOW: u8 = 4;
const LOOKING: u8 = 5;
const SIZE: u8 = 6;
const INPUT: u8 = 7;
const TAKEN: u8 = 8;
const READ_HISTORY: u8 = 9;
const COLOURS: u8 = 10;
const SESSION: u8 = 11;
const START_REPORT: u8 = 12;
const TELL: u8 = 13;
const SEND_TEXT: u8 = 14;
const OPEN_QUICK_TERMINAL: u8 = 15;

pub const FIRST_VERSION_WITH_SENT_TEXTS: u16 = 3;
pub const FIRST_VERSION_WITH_A_NAMED_RELAY: u16 = 4;
pub const FIRST_VERSION_WITH_THE_QUICK_TERMINAL: u16 = 5;
pub const FIRST_VERSION_WITH_A_NAMED_DISTRIBUTION: u16 = 6;
pub const FIRST_VERSION_WITH_OTHER_DEVICES_ON_WINDOWS: u16 = 6;
pub const FIRST_VERSION_WITH_THE_ACT_THAT_JOINS_AND_OPENS: u16 = 7;

pub const FIRST_ANSWER: u8 = 33;
pub const TABS: u8 = 34;
pub const TERMINAL: u8 = 35;
pub const BELL: u8 = 36;
pub const CLIPBOARD: u8 = 37;
pub const SCREEN: u8 = 38;
pub const HISTORY: u8 = 39;
pub const ANSWER: u8 = 40;
pub const INPUT_REFUSED: u8 = 41;
pub const SIZE_REFUSED: u8 = 42;
pub const RECORDS: u8 = 43;
pub const CLOSING: u8 = 44;
pub const TERMINAL_IN_A_DISTRIBUTION: u8 = 45;

pub const REQUEST_FOR_A_NUMBER: u8 = 65;
pub const ACT: u8 = 66;
pub const PAIRING: u8 = 67;
pub const SET_UP: u8 = 68;
pub const STATEMENTS_OF_A_MEMBER: u8 = 69;
pub const CONNECT_AGAIN: u8 = 70;
pub const CHANGE_OF_THE_COMPUTER: u8 = 71;
pub const RELAY: u8 = 72;

pub const NUMBER_FOR_AN_ACT: u8 = 97;
pub const ANSWER_TO_AN_ACT: u8 = 98;
pub const RECORD_OF_A_GROUP: u8 = 99;
pub const LET_IN: u8 = 100;
pub const OPEN_TO_OTHERS: u8 = 101;
pub const ATTACHED: u8 = 102;
pub const OPEN_REMOVALS: u8 = 103;
pub const TRUST_ON_DISK: u8 = 104;
pub const LOG_OF_ACCESS: u8 = 105;
pub const OWN_KEYS: u8 = 106;
pub const ANSWER_TO_SETTING_UP: u8 = 107;
pub const RELAY_OF_A_GROUP: u8 = 108;

pub const DEVICE_COMMAND: u8 = 113;

pub const LINE_OF_A_COMMAND: u8 = 121;
pub const PROBLEM_OF_A_COMMAND: u8 = 122;
pub const END_OF_A_COMMAND: u8 = 123;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KindFromViewer {
    ChangeTabs,
    Start,
    Show,
    Looking,
    Size,
    Input,
    Taken,
    ReadHistory,
    Colours,
    OpenQuickTerminal,
    Session,
    Tell,
    SendText,
    StartReport,
}

impl KindFromViewer {
    pub const ALL: [Self; 14] = [
        Self::ChangeTabs,
        Self::Start,
        Self::Show,
        Self::Looking,
        Self::Size,
        Self::Input,
        Self::Taken,
        Self::ReadHistory,
        Self::Colours,
        Self::OpenQuickTerminal,
        Self::Session,
        Self::Tell,
        Self::SendText,
        Self::StartReport,
    ];

    #[must_use]
    pub const fn byte(self) -> u8 {
        match self {
            Self::ChangeTabs => CHANGE_TABS,
            Self::Start => START,
            Self::Show => SHOW,
            Self::Looking => LOOKING,
            Self::Size => SIZE,
            Self::Input => INPUT,
            Self::Taken => TAKEN,
            Self::ReadHistory => READ_HISTORY,
            Self::Colours => COLOURS,
            Self::OpenQuickTerminal => OPEN_QUICK_TERMINAL,
            Self::Session => SESSION,
            Self::Tell => TELL,
            Self::SendText => SEND_TEXT,
            Self::StartReport => START_REPORT,
        }
    }

    #[must_use]
    pub const fn is_spoken_in(self, version: u16) -> bool {
        match self {
            Self::SendText => version >= FIRST_VERSION_WITH_SENT_TEXTS,
            Self::OpenQuickTerminal => version >= FIRST_VERSION_WITH_THE_QUICK_TERMINAL,
            Self::ChangeTabs
            | Self::Start
            | Self::Show
            | Self::Looking
            | Self::Size
            | Self::Input
            | Self::Taken
            | Self::ReadHistory
            | Self::Colours
            | Self::Session
            | Self::Tell
            | Self::StartReport => true,
        }
    }

    #[must_use]
    pub fn of(byte: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.byte() == byte)
    }
}
