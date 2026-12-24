use hanji_trust::bytes::{Unreadable, array_at_the_start, nothing_is_left, yes_or_no_at_the_start};
use hanji_trust::{BYTES_OF_A_CHALLENGE, Keys, Signature};

use super::place::{BYTES_OF_A_TICKET, Room};

const STATEMENTS: u16 = 4;
const CHALLENGE: u16 = 6;
const ANSWER: u16 = 7;
const PROVEN: u16 = 8;
const OPEN_A_ROOM: u16 = 9;
const ROOM_OPENED: u16 = 10;

const DIGITS_OF_A_ROOM: usize = 4;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromTheRelay {
    Challenge([u8; BYTES_OF_A_CHALLENGE]),
    Taken,
    BringTheStatements,
    RoomOpened(Room),
    NoRoomIsFree,
}

fn opened_room_in(content: &[u8]) -> Result<FromTheRelay, Unreadable> {
    if content.is_empty() {
        return Ok(FromTheRelay::NoRoomIsFree);
    }
    let (digits, rest) = array_at_the_start::<DIGITS_OF_A_ROOM>(content)?;
    let (ticket, rest) = array_at_the_start::<BYTES_OF_A_TICKET>(rest)?;
    nothing_is_left(rest)?;
    if let Some(other) = digits.iter().find(|digit| !digit.is_ascii_digit()) {
        return Err(Unreadable::NotAValue(*other));
    }
    Ok(FromTheRelay::RoomOpened(Room {
        digits: digits.map(char::from).iter().collect(),
        ticket: Some(ticket),
    }))
}

impl FromTheRelay {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let (kind, content) = array_at_the_start(bytes)?;
        match u16::from_be_bytes(kind) {
            CHALLENGE => {
                let (challenge, rest) = array_at_the_start(content)?;
                nothing_is_left(rest)?;
                Ok(Self::Challenge(challenge))
            }
            PROVEN => {
                let (is_taken, rest) = yes_or_no_at_the_start(content)?;
                nothing_is_left(rest)?;
                Ok(if is_taken {
                    Self::Taken
                } else {
                    Self::BringTheStatements
                })
            }
            ROOM_OPENED => opened_room_in(content),
            other => {
                let [_, low] = other.to_be_bytes();
                Err(Unreadable::NotAValue(low))
            }
        }
    }
}

#[must_use]
pub fn answer_to_a_challenge(own: &Keys, signature: &Signature) -> Vec<u8> {
    [
        ANSWER.to_be_bytes().as_slice(),
        &own.to_bytes(),
        signature.bytes(),
    ]
    .concat()
}

#[must_use]
pub fn every_statement_was_given() -> Vec<u8> {
    STATEMENTS.to_be_bytes().to_vec()
}

#[must_use]
pub fn request_for_a_room() -> Vec<u8> {
    OPEN_A_ROOM.to_be_bytes().to_vec()
}
