use std::fmt;
use std::io::{self, ErrorKind};

use nix::unistd::{Uid, gethostname};
use rustix::process::getuid;

use crate::{Failure, Person};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct User {
    number: u32,
}

impl User {
    #[must_use]
    pub fn of_this_program() -> Self {
        Self::numbered(getuid().as_raw())
    }

    #[must_use]
    pub const fn numbered(number: u32) -> Self {
        Self { number }
    }

    pub(super) const fn is_numbered(&self, number: u32) -> bool {
        self.number == number
    }
}

impl fmt::Display for User {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.number)
    }
}

impl Person {
    pub fn of_the_user_database() -> Result<Self, Failure> {
        let user = nix::unistd::User::from_uid(Uid::current())
            .map_err(io::Error::from)?
            .ok_or_else(|| io::Error::from(ErrorKind::NotFound))?;
        Ok(Self {
            name: user.name,
            home: user.dir,
            shell: user.shell,
        })
    }
}

#[must_use]
pub fn name_of_this_computer() -> String {
    gethostname()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
