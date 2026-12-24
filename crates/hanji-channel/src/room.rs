use crate::code::Code;
use crate::failure::Failure;
use crate::noise::{Line, MOST_BYTES_IN_A_FRAME, Side, handshake_of_a_pairing};
use hanji_trust::bytes::{Unreadable, byte_at_the_start, nothing_is_left, yes_or_no_at_the_start};
use hanji_trust::{
    BYTES_OF_A_DIGEST, Card, MOST_BYTES_OF_A_STATEMENT, MOST_STATEMENTS, Purpose, text_for,
};
use snow::HandshakeState;
use spake2::{Ed25519Group, Identity, Password, Spake2};
use std::fmt;
use zeroize::Zeroizing;

const EXCHANGE: u8 = 1;
const HANDSHAKE: u8 = 2;
const SEALED: u8 = 3;
const ENDED: u8 = 4;

const ANOTHER_PIECE_FOLLOWS: u8 = 0;
const THE_LAST_PIECE: u8 = 1;
const BYTES_BEFORE_A_PIECE: usize = 2;
const MOST_BYTES_OF_A_PIECE: usize = MOST_BYTES_IN_A_FRAME - BYTES_BEFORE_A_PIECE;
const MOST_BYTES_OF_A_WHOLE: usize = (MOST_STATEMENTS + 1) * (MOST_BYTES_OF_A_STATEMENT + 2);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PairingEnd {
    CodeDidNotMatch,
    CodeExpired,
    KeysNotProven,
    NameNotAllowed,
    NotApproved,
    RecordNotValid,
    PairingBroken,
    OtherEndLeft,
    Cancelled,
}

impl fmt::Display for PairingEnd {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::CodeDidNotMatch => "code did not match",
            Self::CodeExpired => "code expired",
            Self::KeysNotProven => "keys not proven",
            Self::NameNotAllowed => "name not allowed",
            Self::NotApproved => "not approved",
            Self::RecordNotValid => "record not valid",
            Self::PairingBroken => "pairing broken",
            Self::OtherEndLeft => "other end left",
            Self::Cancelled => "cancelled",
        })
    }
}

impl PairingEnd {
    const fn to_byte(self) -> u8 {
        match self {
            Self::CodeDidNotMatch => 1,
            Self::CodeExpired => 2,
            Self::KeysNotProven => 3,
            Self::NameNotAllowed => 4,
            Self::NotApproved => 5,
            Self::RecordNotValid => 6,
            Self::PairingBroken => 7,
            Self::OtherEndLeft => 8,
            Self::Cancelled => 9,
        }
    }

    const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::CodeDidNotMatch),
            2 => Some(Self::CodeExpired),
            3 => Some(Self::KeysNotProven),
            4 => Some(Self::NameNotAllowed),
            5 => Some(Self::NotApproved),
            6 => Some(Self::RecordNotValid),
            7 => Some(Self::PairingBroken),
            8 => Some(Self::OtherEndLeft),
            9 => Some(Self::Cancelled),
            _ => None,
        }
    }
}

pub enum RoomMessage {
    Exchange(Vec<u8>),
    Handshake(Vec<u8>),
    Sealed(Vec<u8>),
    Ended(PairingEnd),
}

impl RoomMessage {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let (kind, content) = byte_at_the_start(bytes)?;
        match kind {
            EXCHANGE => Ok(Self::Exchange(content.to_vec())),
            HANDSHAKE => Ok(Self::Handshake(content.to_vec())),
            SEALED => Ok(Self::Sealed(content.to_vec())),
            ENDED => Ok(Self::Ended(end_in(content)?)),
            other => Err(Unreadable::NotAValue(other)),
        }
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Exchange(content) => [[EXCHANGE].as_slice(), content].concat(),
            Self::Handshake(content) => [[HANDSHAKE].as_slice(), content].concat(),
            Self::Sealed(content) => [[SEALED].as_slice(), content].concat(),
            Self::Ended(end) => vec![ENDED, end.to_byte()],
        }
    }
}

fn end_in(content: &[u8]) -> Result<PairingEnd, Unreadable> {
    let (byte, rest) = byte_at_the_start(content)?;
    nothing_is_left(rest)?;
    PairingEnd::from_byte(byte).ok_or(Unreadable::NotAValue(byte))
}

pub struct Exchange {
    state: Spake2<Ed25519Group>,
    room: String,
}

impl Exchange {
    pub fn begin(code: &Code, side: Side) -> (Self, RoomMessage) {
        let password = Password::new(code.secret());
        let approving = identity_of(Purpose::ApprovingEndOfAPairing, code);
        let joining = identity_of(Purpose::JoiningEndOfAPairing, code);
        let (state, message) = match side {
            Side::Answering => Spake2::start_a(&password, &approving, &joining),
            Side::Asking => Spake2::start_b(&password, &approving, &joining),
        };
        let exchange = Self {
            state,
            room: code.room().to_owned(),
        };
        (exchange, RoomMessage::Exchange(message))
    }

    pub fn finish(self, message: &[u8], side: Side) -> Result<Option<HandshakeState>, Failure> {
        let Ok(key) = self.state.finish(message).map(Zeroizing::new) else {
            return Ok(None);
        };
        let Some(key) = key.first_chunk::<BYTES_OF_A_DIGEST>() else {
            return Ok(None);
        };
        let prologue = text_for(Purpose::HandshakeOfAPairing, self.room.as_bytes());
        handshake_of_a_pairing(key, &prologue, side).map(Some)
    }
}

fn identity_of(purpose: Purpose, code: &Code) -> Identity {
    Identity::new(&text_for(purpose, code.room().as_bytes()))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WholeKind {
    Introduction,
    Record,
    Joined,
    Ended,
}

impl WholeKind {
    const fn to_byte(self) -> u8 {
        match self {
            Self::Introduction => 1,
            Self::Record => 2,
            Self::Joined => 3,
            Self::Ended => 4,
        }
    }

    const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Introduction),
            2 => Some(Self::Record),
            3 => Some(Self::Joined),
            4 => Some(Self::Ended),
            _ => None,
        }
    }
}

pub struct Whole {
    pub kind: WholeKind,
    pub content: Vec<u8>,
}

pub enum Opened {
    Piece,
    Whole(Whole),
    Broken,
}

pub struct ProvenLine {
    line: Line,
    pieces: Vec<u8>,
}

impl ProvenLine {
    pub fn after(handshake: HandshakeState) -> Result<Self, Failure> {
        Ok(Self {
            line: Line::after(handshake)?,
            pieces: Vec::new(),
        })
    }

    pub fn text_of(&self, purpose: Purpose, card: &Card) -> Result<Vec<u8>, Failure> {
        let card = card.to_bytes().map_err(Failure::NotWritten)?;
        Ok(text_for(
            purpose,
            &[self.line.handshake_hash(), &card].concat(),
        ))
    }

    pub fn seal(&mut self, whole: &Whole) -> Result<Vec<Vec<u8>>, Failure> {
        let kind = whole.kind.to_byte();
        let mut rest = whole.content.as_slice();
        let mut messages = Vec::new();
        while let Some((piece, after)) = rest.split_at_checked(MOST_BYTES_OF_A_PIECE)
            && !after.is_empty()
        {
            messages.push(self.sealed([kind, ANOTHER_PIECE_FOLLOWS], piece)?);
            rest = after;
        }
        messages.push(self.sealed([kind, THE_LAST_PIECE], rest)?);
        Ok(messages)
    }

    fn sealed(
        &mut self,
        before_the_piece: [u8; BYTES_BEFORE_A_PIECE],
        piece: &[u8],
    ) -> Result<Vec<u8>, Failure> {
        let plain = [before_the_piece.as_slice(), piece].concat();
        Ok(RoomMessage::Sealed(self.line.seal(&plain)?).to_bytes())
    }

    pub fn open(&mut self, sealed: &[u8]) -> Opened {
        let Some(plain) = self.line.open(sealed) else {
            return Opened::Broken;
        };
        let Ok((kind, rest)) = byte_at_the_start(&plain) else {
            return Opened::Broken;
        };
        let (Some(kind), Ok((is_the_last, piece))) =
            (WholeKind::from_byte(kind), yes_or_no_at_the_start(rest))
        else {
            return Opened::Broken;
        };
        if self.pieces.len() + piece.len() > MOST_BYTES_OF_A_WHOLE {
            return Opened::Broken;
        }
        self.pieces.extend(piece);
        if is_the_last {
            Opened::Whole(Whole {
                kind,
                content: std::mem::take(&mut self.pieces),
            })
        } else {
            Opened::Piece
        }
    }
}

pub fn whole_of_an_end(end: PairingEnd) -> Whole {
    Whole {
        kind: WholeKind::Ended,
        content: vec![end.to_byte()],
    }
}

pub fn end_told_in(whole: &Whole) -> PairingEnd {
    match whole.kind {
        WholeKind::Ended => end_in(&whole.content).unwrap_or(PairingEnd::PairingBroken),
        WholeKind::Introduction | WholeKind::Record | WholeKind::Joined => {
            PairingEnd::PairingBroken
        }
    }
}

pub fn end_from_the_other(
    line: &mut ProvenLine,
    message: Result<RoomMessage, Unreadable>,
) -> PairingEnd {
    let Ok(RoomMessage::Sealed(sealed)) = message else {
        return PairingEnd::PairingBroken;
    };
    match line.open(&sealed) {
        Opened::Whole(whole) => end_told_in(&whole),
        Opened::Piece | Opened::Broken => PairingEnd::PairingBroken,
    }
}
