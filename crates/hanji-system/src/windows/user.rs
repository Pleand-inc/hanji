use std::env;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, ErrorKind};

use windows_permissions::utilities::current_process_sid;
use windows_permissions::wrappers::ConvertSidToStringSid;
use winsafe::GetComputerName;

use super::command::command_interpreter;
use crate::{Failure, Person};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct User {
    number: String,
}

fn number_of_the_user() -> io::Result<String> {
    let number = ConvertSidToStringSid(&*current_process_sid()?)?;
    Ok(number.to_string_lossy().into_owned())
}

impl User {
    #[must_use]
    pub fn of_this_program() -> Self {
        Self {
            number: number_of_the_user().unwrap_or_default(),
        }
    }

    pub(super) fn into_number(self) -> String {
        self.number
    }

    pub(super) fn is_numbered(&self, number: &OsStr) -> bool {
        !self.number.is_empty() && number == self.number.as_str()
    }
}

impl fmt::Display for User {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.number)
    }
}

fn given<T>(value: Option<T>) -> Result<T, Failure> {
    value.ok_or_else(|| io::Error::from(ErrorKind::NotFound).into())
}

impl Person {
    pub fn of_the_user_database() -> Result<Self, Failure> {
        Ok(Self {
            name: given(env::var("USERNAME").ok())?,
            home: given(env::home_dir())?,
            shell: command_interpreter(),
        })
    }
}

#[must_use]
pub fn name_of_this_computer() -> String {
    GetComputerName().unwrap_or_default()
}
