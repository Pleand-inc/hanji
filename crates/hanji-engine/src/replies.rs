use std::collections::TryReserveError;
use std::fmt::{self, Write};
use std::mem;

use crate::cursor_look::CursorLook;
use crate::growing::Growth;
use crate::look::Look;
use crate::look_writing::write_the_values_of;
use crate::place::{Place, Span};
use crate::refusal::Refusal;
use crate::size::Size;
use crate::state::{PartOfTheState, StateWriter, text_of_at_most};
use crate::viewer_colors::Rgb;
use hanji_engine_rules::fits;

const MOST_BYTES_THAT_WAIT: usize = 65_536;
const ROOM_FOR_ONE_REPLY: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndOfAnOsc {
    Bell,
    StringTerminator,
}

impl EndOfAnOsc {
    pub fn made_by(last_byte: u8) -> Self {
        if last_byte == b'\\' {
            Self::StringTerminator
        } else {
            Self::Bell
        }
    }

    fn bytes(self) -> &'static str {
        match self {
            Self::Bell => "\x07",
            Self::StringTerminator => "\x1B\\",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModeState {
    NotNamed,
    Set,
    NotSet,
}

impl ModeState {
    pub fn of(is_set: bool) -> Self {
        if is_set { Self::Set } else { Self::NotSet }
    }

    fn number(self) -> u8 {
        match self {
            Self::NotNamed => 0,
            Self::Set => 1,
            Self::NotSet => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorOf {
    Text,
    Background,
}

impl ColorOf {
    fn number(self) -> u8 {
        match self {
            Self::Text => 10,
            Self::Background => 11,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reply {
    Attributes,
    SecondAttributes,
    Version,
    Ready,
    PlaceOfTheCursor(Place),
    Mode(u16, ModeState),
    PrivateMode(u16, ModeState),
    KeyboardFlags(u8),
    Size(Size),
    Look(Look),
    ShapeOfTheCursor(CursorLook),
    Margins(Span),
    NoSuchSetting,
    Color(ColorOf, Rgb, EndOfAnOsc),
    StatusesThatCount(EndOfAnOsc),
}

impl fmt::Display for Reply {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Attributes => out.write_str("\x1B[?62;22;52c"),
            Self::SecondAttributes => out.write_str("\x1B[>1;0;0c"),
            Self::Version => out.write_str(concat!(
                "\x1BP>|hanji ",
                env!("CARGO_PKG_VERSION"),
                "\x1B\\"
            )),
            Self::Ready => out.write_str("\x1B[0n"),
            Self::PlaceOfTheCursor(Place { row, column }) => {
                write!(out, "\x1B[{};{}R", row + 1, column + 1)
            }
            Self::Mode(number, state) => write!(out, "\x1B[{number};{}$y", state.number()),
            Self::PrivateMode(number, state) => {
                write!(out, "\x1B[?{number};{}$y", state.number())
            }
            Self::KeyboardFlags(flags) => write!(out, "\x1B[?{flags}u"),
            Self::Size(Size { columns, rows }) => write!(out, "\x1B[8;{rows};{columns}t"),
            Self::Look(look) => {
                out.write_str("\x1BP1$r")?;
                write_the_values_of(*look, out)?;
                out.write_str("m\x1B\\")
            }
            Self::ShapeOfTheCursor(look) => {
                write!(out, "\x1BP1$r{} q\x1B\\", look.number_of_the_shape())
            }
            Self::Margins(Span { first, end }) => {
                write!(out, "\x1BP1$r{};{end}r\x1B\\", first + 1)
            }
            Self::NoSuchSetting => out.write_str("\x1BP0$r\x1B\\"),
            Self::Color(of, Rgb { red, green, blue }, end) => write!(
                out,
                "\x1B]{};rgb:{red:02x}{red:02x}/{green:02x}{green:02x}/{blue:02x}{blue:02x}{}",
                of.number(),
                end.bytes()
            ),
            Self::StatusesThatCount(end) => write!(
                out,
                "\x1B]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth{}",
                end.bytes()
            ),
        }
    }
}

#[derive(Debug, Default)]
pub struct Replies {
    waiting: String,
}

impl Write for Replies {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        let limit = self.waiting.capacity().min(MOST_BYTES_THAT_WAIT);
        if !fits(self.waiting.len(), part.len(), limit) {
            return Err(fmt::Error);
        }
        self.waiting.push_str(part);
        Ok(())
    }
}

impl Replies {
    pub fn add(&mut self, reply: Reply) -> Result<(), TryReserveError> {
        let held = self.waiting.len();
        let growth = Growth {
            fewest: ROOM_FOR_ONE_REPLY,
            most: MOST_BYTES_THAT_WAIT,
        };
        if held < MOST_BYTES_THAT_WAIT && self.waiting.capacity() - held < ROOM_FOR_ONE_REPLY {
            self.waiting.try_reserve_exact(growth.after(held))?;
        }
        if write!(self, "{reply}").is_err() {
            self.waiting.truncate(held);
        }
        Ok(())
    }

    pub fn hand_out(&mut self) -> Vec<u8> {
        mem::take(&mut self.waiting).into_bytes()
    }
}

impl PartOfTheState for Replies {
    fn write_to(&self, state: &mut StateWriter) {
        state.put_with_the_length(self.waiting.as_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            waiting: text_of_at_most(state, MOST_BYTES_THAT_WAIT)?,
        })
    }
}
