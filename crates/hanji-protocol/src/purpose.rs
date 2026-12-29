use crate::kind::KindFromViewer;

const ATTACH: u8 = 1;
const TAKE_OVER: u8 = 2;
const REPORT: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Purpose {
    Attach,
    TakeOver,
    Report,
}

impl Purpose {
    pub(crate) const fn byte(self) -> u8 {
        match self {
            Self::Attach => ATTACH,
            Self::TakeOver => TAKE_OVER,
            Self::Report => REPORT,
        }
    }

    pub(crate) const fn of(byte: u8) -> Option<Self> {
        match byte {
            ATTACH => Some(Self::Attach),
            TAKE_OVER => Some(Self::TakeOver),
            REPORT => Some(Self::Report),
            _ => None,
        }
    }

    #[must_use]
    pub const fn takes(self, kind: KindFromViewer) -> bool {
        match kind {
            KindFromViewer::ChangeTabs
            | KindFromViewer::Start
            | KindFromViewer::Show
            | KindFromViewer::Looking
            | KindFromViewer::Size
            | KindFromViewer::Input
            | KindFromViewer::Taken
            | KindFromViewer::ReadHistory
            | KindFromViewer::Colours
            | KindFromViewer::OpenQuickTerminal => matches!(self, Self::Attach),
            KindFromViewer::Session
            | KindFromViewer::Tell
            | KindFromViewer::SendText
            | KindFromViewer::StartReport => matches!(self, Self::Report),
        }
    }
}
