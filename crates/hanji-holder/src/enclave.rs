mod failure;
#[cfg_attr(unix, path = "enclave/program_on_unix.rs")]
#[cfg_attr(windows, path = "enclave/program_on_windows.rs")]
mod program;
mod request;

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use failure::Failure;
pub use request::{KeyKind, Question};

use program::output_of;
use request::Request;

pub const BYTES_OF_A_PUBLIC_KEY: usize = 65;
pub const BYTES_OF_A_SIGNATURE: usize = 64;
pub const LONGEST_WAIT_WITHOUT_A_QUESTION: Duration = Duration::from_secs(10);

const NAME_OF_THE_PROGRAM: &str = if cfg!(windows) {
    "hanji-enclave.exe"
} else {
    "hanji-enclave"
};
const OF_THE_NEXT_VERSION: &str = "next";
const YES: u8 = 1;
const NO: u8 = 0;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Enclave {
    program: PathBuf,
}

const fn longest_wait_for_a_new_key(kind: KeyKind) -> Option<Duration> {
    match kind {
        KeyKind::Approval if cfg!(windows) => None,
        KeyKind::Device | KeyKind::Approval => Some(LONGEST_WAIT_WITHOUT_A_QUESTION),
    }
}

fn of_a_known_length<const LENGTH: usize>(answer: &[u8]) -> Result<[u8; LENGTH], Failure> {
    answer.try_into().map_err(Failure::OfAnotherLength)
}

impl Enclave {
    #[must_use]
    pub fn reached_by(program: PathBuf) -> Self {
        Self { program }
    }

    #[must_use]
    pub fn in_the_folder(programs: &Path) -> Self {
        Self::reached_by(programs.join(NAME_OF_THE_PROGRAM))
    }

    pub fn goes_to_the_next_version(&self) -> io::Result<()> {
        let next = self.program.with_added_extension(OF_THE_NEXT_VERSION);
        match fs::rename(next, &self.program) {
            Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(()),
            moved => moved,
        }
    }

    fn answer_without_a_question(&self, request: &Request) -> Result<Vec<u8>, Failure> {
        output_of(
            &self.program,
            &request.bytes()?,
            Some(LONGEST_WAIT_WITHOUT_A_QUESTION),
        )
    }

    pub fn is_there(&self) -> Result<bool, Failure> {
        let answer = self.answer_without_a_question(&Request::of_a_kind(5))?;
        match of_a_known_length(&answer)? {
            [NO] => Ok(false),
            [YES] => Ok(true),
            [other] => Err(Failure::NeitherYesNorNo(other)),
        }
    }

    pub fn make_a_key(&self, kind: KeyKind) -> Result<Vec<u8>, Failure> {
        let request = Request::of_a_kind(1).with(&[kind.byte()]);
        let wrapped = output_of(
            &self.program,
            &request.bytes()?,
            longest_wait_for_a_new_key(kind),
        )?;
        if wrapped.is_empty() {
            Err(Failure::NoKeyInTheAnswer)
        } else {
            Ok(wrapped)
        }
    }

    pub fn public_key(&self, wrapped: &[u8]) -> Result<[u8; BYTES_OF_A_PUBLIC_KEY], Failure> {
        let request = Request::of_a_kind(2).with(wrapped);
        of_a_known_length(&self.answer_without_a_question(&request)?)
    }

    pub fn sign(
        &self,
        wrapped: &[u8],
        message: &[u8],
    ) -> Result<[u8; BYTES_OF_A_SIGNATURE], Failure> {
        let request = Request::of_a_kind(3).with(wrapped).with(message);
        of_a_known_length(&self.answer_without_a_question(&request)?)
    }

    pub fn sign_after_asking(
        &self,
        wrapped: &[u8],
        question: &Question,
    ) -> Result<[u8; BYTES_OF_A_SIGNATURE], Failure> {
        let request = Request::of_a_kind(4)
            .with(wrapped)
            .with(question.reason.as_bytes())
            .with(&question.message);
        of_a_known_length(&output_of(&self.program, &request.bytes()?, None)?)
    }
}
