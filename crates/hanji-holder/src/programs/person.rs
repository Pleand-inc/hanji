use std::io;
use std::path::PathBuf;

use nix::unistd::{Uid, User};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub home: PathBuf,
    pub shell: PathBuf,
}

impl Person {
    pub fn of_the_user_database() -> io::Result<Self> {
        let user = User::from_uid(Uid::current())?
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        Ok(Self {
            name: user.name,
            home: user.dir,
            shell: user.shell,
        })
    }
}
