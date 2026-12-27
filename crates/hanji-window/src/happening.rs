use hanji_configuration::pipe::told::KeyPhase;

use crate::places_of_the_keys::Place;

const WM_SIZE: u32 = 0x0005;
const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const WM_DEADCHAR: u32 = 0x0103;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_SYSCHAR: u32 = 0x0106;
const WM_SYSDEADCHAR: u32 = 0x0107;
const WM_TIMER: u32 = 0x0113;
const WM_ENTERSIZEMOVE: u32 = 0x0231;
const WM_EXITSIZEMOVE: u32 = 0x0232;

const KEYS_WITH_ALT: [u32; 4] = [WM_SYSKEYDOWN, WM_SYSKEYUP, WM_SYSCHAR, WM_SYSDEADCHAR];
const SIZE_MINIMIZED: usize = 1;
const VK_SPACE: usize = 0x20;
const VK_F4: usize = 0x73;
const VK_PROCESSKEY: usize = 0xE5;
const VK_PACKET: usize = 0xE7;

const BIT_OF_AN_EXTENDED_KEY: u32 = 1 << 24;
const BIT_OF_A_KEY_THAT_WAS_DOWN: u32 = 1 << 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Message {
    pub number: u32,
    pub first: usize,
    pub second: isize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MovedKey {
    pub virtual_key: u16,
    pub place: Place,
    pub phase: KeyPhase,
    pub times: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Happening {
    Key(MovedKey),
    KeyOfTheInputMethod,
    Character(u16),
    DeadCharacter,
    Focused,
    Unfocused,
    Sized { width: u16, height: u16 },
    Minimised,
    BeganToMove,
    EndedToMove,
    TheSettingsChanged,
    Paint,
    Tick,
}

impl Message {
    #[must_use]
    pub fn happening(self) -> Option<Happening> {
        if self.is_for_windows() {
            return None;
        }
        match self.number {
            WM_KEYDOWN | WM_SYSKEYDOWN => self.pressed_key(),
            WM_KEYUP | WM_SYSKEYUP => self.moved_key(KeyPhase::Release),
            WM_CHAR | WM_SYSCHAR => u16::try_from(self.first).ok().map(Happening::Character),
            WM_DEADCHAR | WM_SYSDEADCHAR => Some(Happening::DeadCharacter),
            WM_SETFOCUS => Some(Happening::Focused),
            WM_KILLFOCUS => Some(Happening::Unfocused),
            WM_SIZE if self.first == SIZE_MINIMIZED => Some(Happening::Minimised),
            WM_SIZE => {
                let [width, height] = halves_of(self.second);
                Some(Happening::Sized { width, height })
            }
            WM_ENTERSIZEMOVE => Some(Happening::BeganToMove),
            WM_EXITSIZEMOVE => Some(Happening::EndedToMove),
            WM_SETTINGCHANGE => Some(Happening::TheSettingsChanged),
            WM_PAINT => Some(Happening::Paint),
            WM_TIMER => Some(Happening::Tick),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_kept_from_the_menu_of_windows(self) -> bool {
        KEYS_WITH_ALT.contains(&self.number) && !self.is_for_windows()
    }

    fn is_for_windows(self) -> bool {
        match self.number {
            WM_SYSKEYDOWN | WM_SYSKEYUP => [VK_SPACE, VK_F4].contains(&self.first),
            WM_SYSCHAR => self.first == VK_SPACE,
            _ => false,
        }
    }

    fn pressed_key(self) -> Option<Happening> {
        if [VK_PROCESSKEY, VK_PACKET].contains(&self.first) {
            return Some(Happening::KeyOfTheInputMethod);
        }
        self.moved_key(if bits_of(self.second) & BIT_OF_A_KEY_THAT_WAS_DOWN == 0 {
            KeyPhase::Press
        } else {
            KeyPhase::Repeat
        })
    }

    fn moved_key(self, phase: KeyPhase) -> Option<Happening> {
        let bits = bits_of(self.second);
        let [times, more_times, scan_code, _] = bits.to_le_bytes();
        Some(Happening::Key(MovedKey {
            virtual_key: u16::try_from(self.first).ok()?,
            place: Place::of(scan_code, bits & BIT_OF_AN_EXTENDED_KEY != 0),
            phase,
            times: u16::from_le_bytes([times, more_times]),
        }))
    }
}

fn bits_of(second: isize) -> u32 {
    u32::try_from(second & 0xFFFF_FFFF).unwrap_or_default()
}

fn halves_of(second: isize) -> [u16; 2] {
    let [low, high, lower_of_the_height, higher_of_the_height] = bits_of(second).to_le_bytes();
    [
        u16::from_le_bytes([low, high]),
        u16::from_le_bytes([lower_of_the_height, higher_of_the_height]),
    ]
}
