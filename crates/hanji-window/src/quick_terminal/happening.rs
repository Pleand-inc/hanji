use crate::happening::Message;
use crate::typing::Held;

const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const WM_TIMER: u32 = 0x0113;
const WM_HOTKEY: u32 = 0x0312;
const MOD_ALT: isize = 0x0001;
const MOD_CONTROL: isize = 0x0002;
const MOD_SHIFT: isize = 0x0004;
pub const TIMER_OF_A_PRESS_THAT_WAITS: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Happening {
    TheKeyWasPressed { held: Held },
    ThePressHasWaitedLongEnough,
    TheCloseWasAsked,
    AClickWillActivateIt,
    TheKeyboardMoved,
    TheDisplaysChanged,
    Tick,
    Paint,
}

fn held_at_the_press(message: Message) -> Held {
    let is_held = |modifier: isize| message.second & modifier != 0;
    Held {
        shift: is_held(MOD_SHIFT),
        control: is_held(MOD_CONTROL),
        alt: is_held(MOD_ALT),
    }
}

impl Happening {
    #[must_use]
    pub fn told_by(message: Message) -> Option<Self> {
        match message.number {
            WM_HOTKEY => Some(Self::TheKeyWasPressed {
                held: held_at_the_press(message),
            }),
            WM_CLOSE => Some(Self::TheCloseWasAsked),
            WM_MOUSEACTIVATE => Some(Self::AClickWillActivateIt),
            WM_SETFOCUS | WM_KILLFOCUS => Some(Self::TheKeyboardMoved),
            WM_DISPLAYCHANGE => Some(Self::TheDisplaysChanged),
            WM_TIMER if message.first == TIMER_OF_A_PRESS_THAT_WAITS => {
                Some(Self::ThePressHasWaitedLongEnough)
            }
            WM_TIMER => Some(Self::Tick),
            WM_PAINT => Some(Self::Paint),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_kept_from_windows(self) -> bool {
        match self {
            Self::TheKeyWasPressed { .. } | Self::TheCloseWasAsked | Self::Paint => true,
            Self::ThePressHasWaitedLongEnough
            | Self::AClickWillActivateIt
            | Self::TheKeyboardMoved
            | Self::TheDisplaysChanged
            | Self::Tick => false,
        }
    }
}
