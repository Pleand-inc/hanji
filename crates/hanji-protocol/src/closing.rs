use std::fmt;

use crate::body::nothing_is_left;
use crate::fault::{Fault, NotWritten};
use crate::fields::{
    array_at_the_start, byte_at_the_start, bytes_of_versions, text_at_the_start,
    text_with_its_length, versions_at_the_start,
};
use crate::frame::framed;
use crate::kind::CLOSING;
use crate::versions::Versions;

const VERSION_NOT_COMMON: u8 = 1;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SpokenByTheHolder {
    pub versions: Versions,
    pub version_of_the_holder: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reason {
    VersionNotCommon(SpokenByTheHolder),
    MessageSize,
    MessageMalformed,
    TooManyRequests,
    ViewerSilent,
    TooManyViewers,
    OnlyOnThisComputer,
    HandedOver,
    NewVersionMissing,
    StateNotRead,
    TrialFailed,
    StateNotWritten,
    HandoverTimedOut,
    Busy,
    NoMemory,
    OfALaterVersion(u8),
}

impl Reason {
    const WITHOUT_FIELDS: [Self; 14] = [
        Self::MessageSize,
        Self::MessageMalformed,
        Self::TooManyRequests,
        Self::ViewerSilent,
        Self::TooManyViewers,
        Self::OnlyOnThisComputer,
        Self::HandedOver,
        Self::NewVersionMissing,
        Self::StateNotRead,
        Self::TrialFailed,
        Self::StateNotWritten,
        Self::HandoverTimedOut,
        Self::Busy,
        Self::NoMemory,
    ];

    const fn byte(&self) -> u8 {
        match self {
            Self::VersionNotCommon(_) => VERSION_NOT_COMMON,
            Self::MessageSize => 2,
            Self::MessageMalformed => 3,
            Self::TooManyRequests => 4,
            Self::ViewerSilent => 5,
            Self::TooManyViewers => 6,
            Self::OnlyOnThisComputer => 7,
            Self::HandedOver => 8,
            Self::NewVersionMissing => 9,
            Self::StateNotRead => 10,
            Self::TrialFailed => 11,
            Self::StateNotWritten => 12,
            Self::HandoverTimedOut => 13,
            Self::Busy => 14,
            Self::NoMemory => 15,
            Self::OfALaterVersion(byte) => *byte,
        }
    }

    fn read(byte: u8, fields: &[u8]) -> Result<Self, Fault> {
        if byte == VERSION_NOT_COMMON {
            let (versions, rest) = versions_at_the_start(fields)?;
            let (version_of_the_holder, rest) = text_at_the_start(rest)?;
            nothing_is_left(rest)?;
            return Ok(Self::VersionNotCommon(SpokenByTheHolder {
                versions,
                version_of_the_holder,
            }));
        }
        let known = Self::WITHOUT_FIELDS
            .into_iter()
            .find(|reason| reason.byte() == byte);
        match known {
            Some(reason) => {
                nothing_is_left(fields)?;
                Ok(reason)
            }
            None => Ok(Self::OfALaterVersion(byte)),
        }
    }

    fn fields(&self) -> Result<Vec<u8>, NotWritten> {
        match self {
            Self::VersionNotCommon(spoken) => Ok([
                bytes_of_versions(spoken.versions).as_slice(),
                &text_with_its_length(&spoken.version_of_the_holder)?,
            ]
            .concat()),
            Self::MessageSize
            | Self::MessageMalformed
            | Self::TooManyRequests
            | Self::ViewerSilent
            | Self::TooManyViewers
            | Self::OnlyOnThisComputer
            | Self::HandedOver
            | Self::NewVersionMissing
            | Self::StateNotRead
            | Self::TrialFailed
            | Self::StateNotWritten
            | Self::HandoverTimedOut
            | Self::Busy
            | Self::NoMemory
            | Self::OfALaterVersion(_) => Ok(Vec::new()),
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::VersionNotCommon(_) => "version-not-common",
            Self::MessageSize => "message-size",
            Self::MessageMalformed => "message-malformed",
            Self::TooManyRequests => "too-many-requests",
            Self::ViewerSilent => "viewer-silent",
            Self::TooManyViewers => "too-many-viewers",
            Self::OnlyOnThisComputer => "only-on-this-computer",
            Self::HandedOver => "handed-over",
            Self::NewVersionMissing => "new-version-missing",
            Self::StateNotRead => "state-not-read",
            Self::TrialFailed => "trial-failed",
            Self::StateNotWritten => "state-not-written",
            Self::HandoverTimedOut => "handover-timed-out",
            Self::Busy => "busy",
            Self::NoMemory => "no-memory",
            Self::OfALaterVersion(byte) => {
                return write!(formatter, "the reason {byte} of a later version");
            }
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Closing {
    pub reason: Reason,
    pub handled_messages: u64,
}

impl Closing {
    pub(crate) fn read(body: &[u8]) -> Result<Self, Fault> {
        let (reason, rest) = byte_at_the_start(body)?;
        let (handled_messages, fields) = array_at_the_start(rest)?;
        Ok(Self {
            reason: Reason::read(reason, fields)?,
            handled_messages: u64::from_le_bytes(handled_messages),
        })
    }

    pub(crate) fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        let body = [
            [self.reason.byte()].as_slice(),
            &self.handled_messages.to_le_bytes(),
            &self.reason.fields()?,
        ]
        .concat();
        framed(CLOSING, &body)
    }
}
