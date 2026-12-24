use hanji_trust::bytes::{Unreadable, array_at_the_start, byte_at_the_start, nothing_is_left};
use std::fmt;

const DATA: u8 = 1;
const STATEMENTS: u8 = 2;
const ACKNOWLEDGEMENT: u8 = 3;
const ALIVE: u8 = 4;
const END: u8 = 5;
const PROOF: u8 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndReason {
    WindowLeft,
    Age,
    HandedOver,
    FrameNotAuthentic,
    FrameTooLarge,
    TurnedOff,
    TakenOffTheList,
    NotAMember,
    EndedAtTheComputer,
    NewerVersionNeeded,
}

impl EndReason {
    #[must_use]
    pub const fn opens_again(self) -> bool {
        match self {
            Self::Age | Self::HandedOver | Self::FrameNotAuthentic | Self::FrameTooLarge => true,
            Self::WindowLeft
            | Self::TurnedOff
            | Self::TakenOffTheList
            | Self::NotAMember
            | Self::EndedAtTheComputer
            | Self::NewerVersionNeeded => false,
        }
    }

    #[must_use]
    pub const fn is_as_a_cut(self) -> bool {
        match self {
            Self::FrameNotAuthentic | Self::FrameTooLarge => true,
            Self::Age
            | Self::HandedOver
            | Self::WindowLeft
            | Self::TurnedOff
            | Self::TakenOffTheList
            | Self::NotAMember
            | Self::EndedAtTheComputer
            | Self::NewerVersionNeeded => false,
        }
    }

    pub(crate) const fn waits_for_what_was_written(self) -> bool {
        match self {
            Self::WindowLeft | Self::Age | Self::HandedOver => true,
            Self::FrameNotAuthentic
            | Self::FrameTooLarge
            | Self::TurnedOff
            | Self::TakenOffTheList
            | Self::NotAMember
            | Self::EndedAtTheComputer
            | Self::NewerVersionNeeded => false,
        }
    }

    const fn to_byte(self) -> u8 {
        match self {
            Self::WindowLeft => 1,
            Self::Age => 2,
            Self::HandedOver => 3,
            Self::FrameNotAuthentic => 4,
            Self::FrameTooLarge => 5,
            Self::TurnedOff => 6,
            Self::TakenOffTheList => 7,
            Self::NotAMember => 8,
            Self::EndedAtTheComputer => 9,
            Self::NewerVersionNeeded => 10,
        }
    }

    const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::WindowLeft),
            2 => Some(Self::Age),
            3 => Some(Self::HandedOver),
            4 => Some(Self::FrameNotAuthentic),
            5 => Some(Self::FrameTooLarge),
            6 => Some(Self::TurnedOff),
            7 => Some(Self::TakenOffTheList),
            8 => Some(Self::NotAMember),
            9 => Some(Self::EndedAtTheComputer),
            10 => Some(Self::NewerVersionNeeded),
            _ => None,
        }
    }
}

impl fmt::Display for EndReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::WindowLeft => "window left",
            Self::Age => "age",
            Self::HandedOver => "handed over",
            Self::FrameNotAuthentic => "frame not authentic",
            Self::FrameTooLarge => "frame too large",
            Self::TurnedOff => "turned off",
            Self::TakenOffTheList => "taken off the list",
            Self::NotAMember => "not a member",
            Self::EndedAtTheComputer => "ended at the computer",
            Self::NewerVersionNeeded => "newer version needed",
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Frame {
    Data(Vec<u8>),
    Statements(Vec<u8>),
    Acknowledgement(u64),
    Alive,
    End(EndReason),
    Proof(Vec<u8>),
}

impl Frame {
    pub fn read(plain: &[u8]) -> Result<Self, Unreadable> {
        let (kind, content) = byte_at_the_start(plain)?;
        match kind {
            DATA => Ok(Self::Data(content.to_vec())),
            STATEMENTS => Ok(Self::Statements(content.to_vec())),
            ACKNOWLEDGEMENT => {
                let (count, rest) = array_at_the_start(content)?;
                nothing_is_left(rest)?;
                Ok(Self::Acknowledgement(u64::from_be_bytes(count)))
            }
            ALIVE => {
                nothing_is_left(content)?;
                Ok(Self::Alive)
            }
            END => {
                let (reason, rest) = byte_at_the_start(content)?;
                nothing_is_left(rest)?;
                EndReason::from_byte(reason)
                    .map(Self::End)
                    .ok_or(Unreadable::NotAValue(reason))
            }
            PROOF => Ok(Self::Proof(content.to_vec())),
            other => Err(Unreadable::NotAValue(other)),
        }
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Data(content) => [[DATA].as_slice(), content].concat(),
            Self::Statements(content) => [[STATEMENTS].as_slice(), content].concat(),
            Self::Acknowledgement(count) => {
                [[ACKNOWLEDGEMENT].as_slice(), &count.to_be_bytes()].concat()
            }
            Self::Alive => vec![ALIVE],
            Self::End(reason) => vec![END, reason.to_byte()],
            Self::Proof(content) => [[PROOF].as_slice(), content].concat(),
        }
    }

    pub(crate) const fn is_acknowledged(&self) -> bool {
        match self {
            Self::Data(_) | Self::Statements(_) | Self::Alive => true,
            Self::Acknowledgement(_) | Self::End(_) | Self::Proof(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EndReason, Frame};

    #[test]
    fn a_frame_of_each_kind_is_read_as_it_was_written() {
        let frames = [
            Frame::Data(b"bytes".to_vec()),
            Frame::Statements(b"statements".to_vec()),
            Frame::Acknowledgement(1_000),
            Frame::Alive,
            Frame::End(EndReason::Age),
            Frame::Proof(b"signature".to_vec()),
        ];
        for frame in frames {
            assert_eq!(Frame::read(&frame.to_bytes()).unwrap(), frame);
        }
    }

    #[test]
    fn a_reason_has_the_same_byte_in_both_directions() {
        for byte in 1..=10 {
            let reason = EndReason::from_byte(byte).unwrap();
            assert_eq!(reason.to_byte(), byte);
        }
        assert_eq!(EndReason::from_byte(0), None);
        assert_eq!(EndReason::from_byte(11), None);
    }

    #[test]
    fn bytes_that_are_no_frame_are_refused() {
        for plain in [
            &[][..],
            &[0],
            &[7],
            &[3, 1],
            &[4, 0],
            &[5],
            &[5, 0],
            &[5, 1, 0],
        ] {
            assert!(Frame::read(plain).is_err(), "{plain:?}");
        }
    }
}
