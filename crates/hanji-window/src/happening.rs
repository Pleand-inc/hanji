use std::num::NonZeroU16;

use hanji_configuration::pipe::told::{Button, KeyPhase};

use crate::menus_of_the_app::number_of_the_chosen_item;
use crate::pixel::Pixel;
use crate::places_of_the_keys::Place;

const WM_SIZE: u32 = 0x0005;
const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const WM_DEADCHAR: u32 = 0x0103;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_SYSCHAR: u32 = 0x0106;
const WM_SYSDEADCHAR: u32 = 0x0107;
const WM_SYSCOMMAND: u32 = 0x0112;
const WM_TIMER: u32 = 0x0113;
const WM_UNINITMENUPOPUP: u32 = 0x0125;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_RBUTTONDBLCLK: u32 = 0x0206;
const WM_MBUTTONDOWN: u32 = 0x0207;
const WM_MBUTTONUP: u32 = 0x0208;
const WM_MBUTTONDBLCLK: u32 = 0x0209;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_ENTERMENULOOP: u32 = 0x0211;
const WM_EXITMENULOOP: u32 = 0x0212;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_ENTERSIZEMOVE: u32 = 0x0231;
const WM_EXITSIZEMOVE: u32 = 0x0232;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_DPICHANGED: u32 = 0x02E0;

const KEYS_WITH_ALT: [u32; 4] = [WM_SYSKEYDOWN, WM_SYSKEYUP, WM_SYSCHAR, WM_SYSDEADCHAR];
const HTCLIENT: u16 = 1;
const SIZE_MINIMIZED: usize = 1;
const MF_SYSMENU: u16 = 0x2000;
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
pub enum OfTheMouse {
    WillActivateBy(Button),
    Pressed(Button, Pixel),
    Released(Button, Pixel),
    Moved(Pixel),
    Turned { by: i16, on_the_screen: Pixel },
    Left,
    TakenAway,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Happening {
    Mouse(OfTheMouse),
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
    TheScaleChanged { dots_of_an_inch: NonZeroU16 },
    Paint,
    Tick,
    TheButtonWasMade,
    AMenuOpened,
    TheMenuOfTheWindowClosed,
    AMenuEnded,
    ChosenInTheMenus(u32),
}

impl Message {
    #[must_use]
    pub fn happening_beside_a_made_button(self, number_of_a_made_button: u32) -> Option<Happening> {
        if self.number == number_of_a_made_button {
            return Some(Happening::TheButtonWasMade);
        }
        self.happening()
    }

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
                let [width, height] = halves_of(bits_of(self.second));
                Some(Happening::Sized { width, height })
            }
            WM_ENTERSIZEMOVE => Some(Happening::BeganToMove),
            WM_EXITSIZEMOVE => Some(Happening::EndedToMove),
            WM_SETTINGCHANGE => Some(Happening::TheSettingsChanged),
            WM_DPICHANGED => {
                let [dots_across, _] = halves_of(u32::try_from(self.first & 0xFFFF_FFFF).ok()?);
                NonZeroU16::new(dots_across)
                    .map(|dots_of_an_inch| Happening::TheScaleChanged { dots_of_an_inch })
            }
            WM_PAINT => Some(Happening::Paint),
            WM_TIMER => Some(Happening::Tick),
            WM_ENTERMENULOOP => Some(Happening::AMenuOpened),
            WM_UNINITMENUPOPUP => {
                let [_, of_the_menu] = halves_of(bits_of(self.second));
                (of_the_menu & MF_SYSMENU != 0).then_some(Happening::TheMenuOfTheWindowClosed)
            }
            WM_EXITMENULOOP => Some(Happening::AMenuEnded),
            WM_SYSCOMMAND => number_of_the_chosen_item(self.first).map(Happening::ChosenInTheMenus),
            _ => self.of_the_mouse().map(Happening::Mouse),
        }
    }

    fn of_the_mouse(self) -> Option<OfTheMouse> {
        let halves = halves_of(bits_of(self.second));
        let pixel = pixel_at(halves);
        if let Some(button) = button_that_goes_down(self.number) {
            return Some(OfTheMouse::Pressed(button, pixel));
        }
        match self.number {
            WM_LBUTTONUP => Some(OfTheMouse::Released(Button::Left, pixel)),
            WM_RBUTTONUP => Some(OfTheMouse::Released(Button::Right, pixel)),
            WM_MBUTTONUP => Some(OfTheMouse::Released(Button::Middle, pixel)),
            WM_MOUSEMOVE => Some(OfTheMouse::Moved(pixel)),
            WM_MOUSEWHEEL => {
                let [_, turn] = halves_of(u32::try_from(self.first & 0xFFFF_FFFF).ok()?);
                Some(OfTheMouse::Turned {
                    by: turn.cast_signed(),
                    on_the_screen: pixel,
                })
            }
            WM_MOUSEACTIVATE => {
                let [part_of_the_window, press] = halves;
                button_that_goes_down(press.into())
                    .filter(|_| part_of_the_window == HTCLIENT)
                    .map(OfTheMouse::WillActivateBy)
            }
            WM_MOUSELEAVE => Some(OfTheMouse::Left),
            WM_CAPTURECHANGED => Some(OfTheMouse::TakenAway),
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

fn halves_of(bits: u32) -> [u16; 2] {
    let [first, second, third, fourth] = bits.to_le_bytes();
    [
        u16::from_le_bytes([first, second]),
        u16::from_le_bytes([third, fourth]),
    ]
}

fn pixel_at([x, y]: [u16; 2]) -> Pixel {
    Pixel {
        x: x.cast_signed(),
        y: y.cast_signed(),
    }
}

fn button_that_goes_down(number: u32) -> Option<Button> {
    match number {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => Some(Button::Left),
        WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => Some(Button::Right),
        WM_MBUTTONDOWN | WM_MBUTTONDBLCLK => Some(Button::Middle),
        _ => None,
    }
}
