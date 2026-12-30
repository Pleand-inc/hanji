use std::fs::{self, Permissions};
use std::io::{self, ErrorKind};
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use nix::errno::Errno;
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::sys::socket::{getsockopt, sockopt::LocalPeerCred};

use super::endpoint::Endpoint;
use super::user::User;
use crate::{Caller, Failure};

const MOST_BYTES_OF_A_PLACE: usize = 103;
const FOR_ITS_USER_ALONE: u32 = 0o600;

#[derive(Debug)]
pub struct Listener {
    pub(super) socket: UnixListener,
    pub(super) place: PathBuf,
    pub(super) user: User,
}

fn is_a_connection_of(user: &User, stream: &UnixStream) -> bool {
    getsockopt(stream, LocalPeerCred).is_ok_and(|other| user.is_numbered(other.uid()))
}

fn somebody_waits_at(socket: &UnixListener) -> io::Result<bool> {
    let mut asked = [PollFd::new(socket.as_fd(), PollFlags::POLLIN)];
    loop {
        match poll(&mut asked, PollTimeout::ZERO) {
            Ok(count) => return Ok(count > 0),
            Err(Errno::EINTR) => {}
            Err(cause) => return Err(cause.into()),
        }
    }
}

fn the_system_has_room_for_one_more() -> io::Result<()> {
    UnixDatagram::unbound().map(drop)
}

impl Listener {
    pub fn takes_the_place(place: &Path) -> Result<(), Failure> {
        let length = place.as_os_str().as_bytes().len();
        if length > MOST_BYTES_OF_A_PLACE {
            return Err(Failure::PathTooLong(length));
        }
        Ok(())
    }

    pub fn open(place: PathBuf, user: User) -> Result<Self, Failure> {
        match fs::remove_file(&place) {
            Err(cause) if cause.kind() != ErrorKind::NotFound => return Err(cause.into()),
            Ok(()) | Err(_) => {}
        }
        let socket = UnixListener::bind(&place)?;
        fs::set_permissions(&place, Permissions::from_mode(FOR_ITS_USER_ALONE))?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            place,
            user,
        })
    }

    pub fn next_caller(&self) -> Result<Caller, Failure> {
        if !somebody_waits_at(&self.socket)? {
            return Ok(Caller::Nobody);
        }
        the_system_has_room_for_one_more()?;
        match self.socket.accept() {
            Ok((stream, _)) if is_a_connection_of(&self.user, &stream) => {
                Ok(Endpoint::over(stream).map_or(Caller::TurnedAway, Caller::LetIn))
            }
            Ok(_) => Ok(Caller::TurnedAway),
            Err(cause) if cause.kind() == ErrorKind::WouldBlock => Ok(Caller::Nobody),
            Err(cause)
                if [ErrorKind::Interrupted, ErrorKind::ConnectionAborted]
                    .contains(&cause.kind()) =>
            {
                Ok(Caller::TurnedAway)
            }
            Err(cause) => Err(cause.into()),
        }
    }

    pub fn close(&self) {
        fs::remove_file(&self.place).unwrap_or_else(drop);
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;

    use rustix::process::getuid;

    use super::is_a_connection_of;
    use crate::User;

    #[test]
    fn a_connection_is_of_the_user_of_its_process() {
        let (own, _other) = UnixStream::pair().unwrap();
        let user = getuid().as_raw();
        assert!(is_a_connection_of(&User::numbered(user), &own));
        assert!(!is_a_connection_of(&User::numbered(user + 1), &own));
    }
}
