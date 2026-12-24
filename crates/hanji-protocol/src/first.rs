use std::fmt;

use crate::body::nothing_is_left;
use crate::fault::{Fault, NotWritten};
use crate::fields::{
    array_at_the_start, byte_at_the_start, bytes_of_versions, text_at_the_start,
    text_with_its_length, versions_at_the_start,
};
use crate::frame::{framed, length_in, message_at_the_start};
use crate::kind::{FIRST_ANSWER, FIRST_MESSAGE};
use crate::purpose::Purpose;
use crate::versions::Versions;

pub const BYTES_OF_THE_NUMBER_OF_A_HOLDER: usize = 16;

const NAME: &[u8] = b"hanji";
const BYTES_OF_THE_KIND_AND_THE_NAME: usize = 1 + NAME.len();
const BYTES_OF_THE_VERSIONS_AND_THE_PURPOSE: usize = 5;
const MOST_BYTES_OF_A_TEXT_WITH_ITS_LENGTH: usize = 256;

pub const MOST_BYTES_OF_A_FIRST_MESSAGE: usize = BYTES_OF_THE_KIND_AND_THE_NAME
    + BYTES_OF_THE_VERSIONS_AND_THE_PURPOSE
    + MOST_BYTES_OF_A_TEXT_WITH_ITS_LENGTH;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FirstFault {
    NotHanji,
    Faulty(Fault),
}

impl fmt::Display for FirstFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHanji => formatter.write_str("the first bytes do not name hanji"),
            Self::Faulty(cause) => write!(formatter, "the first message is faulty: {cause}"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FirstMessage {
    pub versions: Versions,
    pub purpose: Purpose,
    pub version_of_the_program: String,
}

impl FirstMessage {
    pub fn at_the_start(buffer: &[u8]) -> Result<Option<(Self, &[u8])>, FirstFault> {
        let Some((length, after)) = buffer.split_first_chunk() else {
            return Ok(None);
        };
        if !can_name_hanji(after) {
            return Err(FirstFault::NotHanji);
        }
        if after.len() < BYTES_OF_THE_KIND_AND_THE_NAME {
            return Ok(None);
        }
        let length = length_in(*length).map_err(FirstFault::Faulty)?;
        if length > MOST_BYTES_OF_A_FIRST_MESSAGE {
            let left_over = length - MOST_BYTES_OF_A_FIRST_MESSAGE;
            return Err(FirstFault::Faulty(Fault::LeftOver(left_over)));
        }
        let Some((message, rest)) = message_at_the_start(buffer).map_err(FirstFault::Faulty)?
        else {
            return Ok(None);
        };
        let fields = message
            .get(BYTES_OF_THE_KIND_AND_THE_NAME..)
            .ok_or(FirstFault::NotHanji)?;
        let first = Self::read(fields).map_err(FirstFault::Faulty)?;
        Ok(Some((first, rest)))
    }

    fn read(fields: &[u8]) -> Result<Self, Fault> {
        let (versions, rest) = versions_at_the_start(fields)?;
        let (purpose, rest) = byte_at_the_start(rest)?;
        let (version_of_the_program, rest) = text_at_the_start(rest)?;
        nothing_is_left(rest)?;
        Ok(Self {
            versions,
            purpose: Purpose::of(purpose).ok_or(Fault::NotAValue(purpose))?,
            version_of_the_program,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        let body = [
            NAME,
            &bytes_of_versions(self.versions),
            &[self.purpose.byte()],
            &text_with_its_length(&self.version_of_the_program)?,
        ]
        .concat();
        framed(FIRST_MESSAGE, &body)
    }
}

fn can_name_hanji(after_the_length: &[u8]) -> bool {
    [FIRST_MESSAGE]
        .iter()
        .chain(NAME)
        .zip(after_the_length)
        .all(|(named, got)| named == got)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HolderNumber(pub [u8; BYTES_OF_THE_NUMBER_OF_A_HOLDER]);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FirstAnswer {
    pub agreed_version: u16,
    pub number_of_the_holder: HolderNumber,
    pub version_of_the_holder: String,
}

impl FirstAnswer {
    pub(crate) fn read(body: &[u8]) -> Result<Self, Fault> {
        let (agreed_version, rest) = array_at_the_start(body)?;
        let (number, rest) = array_at_the_start(rest)?;
        let (version_of_the_holder, rest) = text_at_the_start(rest)?;
        nothing_is_left(rest)?;
        Ok(Self {
            agreed_version: u16::from_le_bytes(agreed_version),
            number_of_the_holder: HolderNumber(number),
            version_of_the_holder,
        })
    }

    pub(crate) fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        let body = [
            self.agreed_version.to_le_bytes().as_slice(),
            &self.number_of_the_holder.0,
            &text_with_its_length(&self.version_of_the_holder)?,
        ]
        .concat();
        framed(FIRST_ANSWER, &body)
    }
}
