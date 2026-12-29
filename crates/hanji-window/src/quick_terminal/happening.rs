use crate::happening::Message;

const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const WM_HOTKEY: u32 = 0x0312;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Happening {
    TheKeyWasPressed,
    TheCloseWasAsked,
    AClickWillActivateIt,
    TheKeyboardMoved,
    TheDisplaysChanged,
    Paint,
}

impl Happening {
    #[must_use]
    pub fn told_by(message: Message) -> Option<Self> {
        match message.number {
            WM_HOTKEY => Some(Self::TheKeyWasPressed),
            WM_CLOSE => Some(Self::TheCloseWasAsked),
            WM_MOUSEACTIVATE => Some(Self::AClickWillActivateIt),
            WM_SETFOCUS | WM_KILLFOCUS => Some(Self::TheKeyboardMoved),
            WM_DISPLAYCHANGE => Some(Self::TheDisplaysChanged),
            WM_PAINT => Some(Self::Paint),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_kept_from_windows(self) -> bool {
        match self {
            Self::TheKeyWasPressed | Self::TheCloseWasAsked | Self::Paint => true,
            Self::AClickWillActivateIt | Self::TheKeyboardMoved | Self::TheDisplaysChanged => false,
        }
    }
}
