use crate::pipe::configuration::ConfigurationOfAWindow;
use crate::pipe::fault::Fault;
use crate::pipe::fields::{
    byte, flag, length, number_of_2_bytes, number_of_4_bytes, number_of_8_bytes, point, size, text,
    texts,
};
use crate::pipe::shape::{Point, Size};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Appearance {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WindowState {
    pub size: Size,
    pub scale: f32,
    pub is_active: bool,
    pub is_visible: bool,
    pub is_moving: bool,
    pub appearance: Appearance,
    pub milliseconds_of_a_double_click: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modifier {
    CapsLock,
    Shift,
    Control,
    Option,
    Command,
    Keypad,
    FunctionKey,
}

impl Modifier {
    fn bit(self) -> u32 {
        match self {
            Self::CapsLock => 0x1_0000,
            Self::Shift => 0x2_0000,
            Self::Control => 0x4_0000,
            Self::Option => 0x8_0000,
            Self::Command => 0x10_0000,
            Self::Keypad => 0x20_0000,
            Self::FunctionKey => 0x80_0000,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Modifiers(pub u32);

impl Modifiers {
    #[must_use]
    pub fn of(held: &[Modifier]) -> Self {
        Self(held.iter().fold(0, |bits, modifier| bits | modifier.bit()))
    }

    #[must_use]
    pub fn hold(self, modifier: Modifier) -> bool {
        self.0 & modifier.bit() != 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyPhase {
    Press,
    Repeat,
    Release,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Letters {
    pub given: String,
    pub without_modifiers: String,
    pub with_shift: String,
    pub with_command: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Key {
    pub phase: KeyPhase,
    pub code: u16,
    pub modifiers: Modifiers,
    pub text: String,
    pub letters: Letters,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ModifierKey {
    pub code: u16,
    pub modifiers_after_it: Modifiers,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MousePhase {
    Press,
    Release,
    Drag,
    Motion,
    PressThatActivates,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Left,
    Right,
    Middle,
    Other(u8),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mouse {
    pub phase: MousePhase,
    pub button: Button,
    pub clicks: u8,
    pub modifiers: Modifiers,
    pub point: Point,
    pub milliseconds: u64,
}

impl Mouse {
    #[must_use]
    pub fn is_of_the_left_button_without_control(&self) -> bool {
        self.button == Button::Left && !self.modifiers.hold(Modifier::Control)
    }

    #[must_use]
    pub fn asks_for_a_menu(&self) -> bool {
        match self.button {
            Button::Left => self.modifiers.hold(Modifier::Control),
            Button::Right => true,
            Button::Middle | Button::Other(_) => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WheelUnit {
    Points,
    Lines,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wheel {
    pub point: Point,
    pub modifiers: Modifiers,
    pub right: f32,
    pub down: f32,
    pub unit: WheelUnit,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Clipboard {
    NeitherTextNorFiles,
    Text(String),
    Files(Vec<String>),
    MoreThanAskedFor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Allowed {
    NotDecided,
    Nothing,
    Notifications,
    NotificationsAndMarks,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Answer {
    pub number: u32,
    pub is_done: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Metrics {
    pub number: u32,
    pub cell: Size,
    pub width_in_pixels: u16,
    pub height_in_pixels: u16,
    pub line_of_macos: f32,
    pub line_of_the_terminal: f32,
    pub families_in_use: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Told {
    Window(WindowState),
    Key(Key),
    ModifierKey(ModifierKey),
    Text(String),
    Composition(String),
    Mouse(Mouse),
    Wheel(Wheel),
    ThePointerLeft,
    Chosen(u32),
    Clipboard {
        question: u32,
        holds: Clipboard,
    },
    Drawn(Answer),
    Metrics(Metrics),
    StartedAgain {
        with_the_default_configuration: bool,
    },
    Pressed(u32),
    Opened(Answer),
    ClipboardWritten(Answer),
    TheWindowWasClosed,
    TheMenuEnded {
        number: u32,
        chosen_line: Option<u32>,
    },
    TheFolderPanelEnded {
        number: u32,
        folder: Option<String>,
    },
    AskedForTheMenuOf(u32),
    WhatMacosAllows(Allowed),
    TheNotificationWasClicked(u32),
    TheNotificationWasGiven(Answer),
    TheFontsOfOneWidth(Vec<String>),
    OfTheOtherWindow(ConfigurationOfAWindow),
    TheKeysNotTaken(KeysNotTaken),
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct KeysNotTaken {
    pub of_other_programs: Vec<String>,
    pub without_use: Vec<String>,
}

impl Told {
    pub fn read(message: &[u8]) -> Result<Self, Fault> {
        let rest = &mut &*message;
        let told = match byte(rest)? {
            1 => Self::Window(window_state(rest)?),
            2 => Self::Key(key(rest)?),
            3 => Self::ModifierKey(ModifierKey {
                code: number_of_2_bytes(rest)?,
                modifiers_after_it: modifiers(rest)?,
            }),
            4 => Self::Text(text(rest)?),
            5 => Self::Composition(text(rest)?),
            6 => Self::Mouse(mouse(rest)?),
            7 => Self::Wheel(wheel(rest)?),
            8 => Self::ThePointerLeft,
            9 => Self::Chosen(number_of_4_bytes(rest)?),
            10 => Self::Clipboard {
                question: number_of_4_bytes(rest)?,
                holds: clipboard(rest)?,
            },
            11 => Self::Drawn(answer(rest)?),
            12 => Self::Metrics(metrics(rest)?),
            13 => Self::StartedAgain {
                with_the_default_configuration: flag(rest)?,
            },
            14 => Self::Pressed(number_of_4_bytes(rest)?),
            15 => Self::Opened(answer(rest)?),
            16 => Self::ClipboardWritten(answer(rest)?),
            17 => Self::TheWindowWasClosed,
            18 => Self::TheMenuEnded {
                number: number_of_4_bytes(rest)?,
                chosen_line: if_flagged(rest, number_of_4_bytes)?,
            },
            19 => Self::TheFolderPanelEnded {
                number: number_of_4_bytes(rest)?,
                folder: if_flagged(rest, text)?,
            },
            20 => Self::AskedForTheMenuOf(number_of_4_bytes(rest)?),
            21 => Self::WhatMacosAllows(allowed(rest)?),
            22 => Self::TheNotificationWasClicked(number_of_4_bytes(rest)?),
            23 => Self::TheNotificationWasGiven(answer(rest)?),
            24 => Self::TheFontsOfOneWidth(texts(rest)?),
            25 => Self::OfTheOtherWindow(ConfigurationOfAWindow::numbered(byte(rest)?)?),
            26 => Self::TheKeysNotTaken(KeysNotTaken {
                of_other_programs: texts(rest)?,
                without_use: texts(rest)?,
            }),
            other => return Err(Fault::UnknownKind(other)),
        };
        if rest.is_empty() {
            Ok(told)
        } else {
            Err(Fault::GoesOn(rest.len()))
        }
    }
}

fn if_flagged<Value>(
    rest: &mut &[u8],
    read: impl Fn(&mut &[u8]) -> Result<Value, Fault>,
) -> Result<Option<Value>, Fault> {
    if flag(rest)? {
        read(rest).map(Some)
    } else {
        Ok(None)
    }
}

fn window_state(rest: &mut &[u8]) -> Result<WindowState, Fault> {
    Ok(WindowState {
        size: size(rest)?,
        scale: length(rest)?,
        is_active: flag(rest)?,
        is_visible: flag(rest)?,
        is_moving: flag(rest)?,
        appearance: if flag(rest)? {
            Appearance::Dark
        } else {
            Appearance::Light
        },
        milliseconds_of_a_double_click: number_of_4_bytes(rest)?,
    })
}

fn modifiers(rest: &mut &[u8]) -> Result<Modifiers, Fault> {
    number_of_4_bytes(rest).map(Modifiers)
}

fn key(rest: &mut &[u8]) -> Result<Key, Fault> {
    Ok(Key {
        phase: match byte(rest)? {
            1 => KeyPhase::Press,
            2 => KeyPhase::Repeat,
            3 => KeyPhase::Release,
            other => return Err(Fault::NotAValue(other)),
        },
        code: number_of_2_bytes(rest)?,
        modifiers: modifiers(rest)?,
        text: text(rest)?,
        letters: Letters {
            given: text(rest)?,
            without_modifiers: text(rest)?,
            with_shift: text(rest)?,
            with_command: text(rest)?,
        },
    })
}

fn mouse(rest: &mut &[u8]) -> Result<Mouse, Fault> {
    Ok(Mouse {
        phase: match byte(rest)? {
            1 => MousePhase::Press,
            2 => MousePhase::Release,
            3 => MousePhase::Drag,
            4 => MousePhase::Motion,
            5 => MousePhase::PressThatActivates,
            other => return Err(Fault::NotAValue(other)),
        },
        button: match byte(rest)? {
            0 => Button::Left,
            1 => Button::Right,
            2 => Button::Middle,
            other => Button::Other(other),
        },
        clicks: byte(rest)?,
        modifiers: modifiers(rest)?,
        point: point(rest)?,
        milliseconds: number_of_8_bytes(rest)?,
    })
}

fn wheel(rest: &mut &[u8]) -> Result<Wheel, Fault> {
    Ok(Wheel {
        point: point(rest)?,
        modifiers: modifiers(rest)?,
        right: length(rest)?,
        down: length(rest)?,
        unit: if flag(rest)? {
            WheelUnit::Points
        } else {
            WheelUnit::Lines
        },
    })
}

fn clipboard(rest: &mut &[u8]) -> Result<Clipboard, Fault> {
    match byte(rest)? {
        0 => Ok(Clipboard::NeitherTextNorFiles),
        1 => text(rest).map(Clipboard::Text),
        2 => texts(rest).map(Clipboard::Files),
        3 => Ok(Clipboard::MoreThanAskedFor),
        other => Err(Fault::NotAValue(other)),
    }
}

fn allowed(rest: &mut &[u8]) -> Result<Allowed, Fault> {
    match byte(rest)? {
        0 => Ok(Allowed::NotDecided),
        1 => Ok(Allowed::Nothing),
        2 => Ok(Allowed::Notifications),
        3 => Ok(Allowed::NotificationsAndMarks),
        other => Err(Fault::NotAValue(other)),
    }
}

fn answer(rest: &mut &[u8]) -> Result<Answer, Fault> {
    Ok(Answer {
        number: number_of_4_bytes(rest)?,
        is_done: flag(rest)?,
    })
}

fn metrics(rest: &mut &[u8]) -> Result<Metrics, Fault> {
    Ok(Metrics {
        number: number_of_4_bytes(rest)?,
        cell: size(rest)?,
        width_in_pixels: number_of_2_bytes(rest)?,
        height_in_pixels: number_of_2_bytes(rest)?,
        line_of_macos: length(rest)?,
        line_of_the_terminal: length(rest)?,
        families_in_use: texts(rest)?,
    })
}
