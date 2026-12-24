use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, ErrorKind};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nix::sys::socket::{getsockopt, sockopt::LocalPeerCred};
use rustix::fs::{FlockOperation, flock};
use rustix::io::Errno;

use super::failure::Failure;

const LOCK: &str = "holder.lock";
const MOST_BYTES_OF_A_SOCKET_PATH: usize = 103;
const FOR_ITS_USER_ALONE: u32 = 0o600;
const MOST_TAKEN_A_ROUND: usize = 64;
const REST_WITHOUT_A_DESCRIPTOR: Duration = Duration::from_millis(100);

#[must_use]
pub fn socket_for_viewers_in(folder: &Path) -> PathBuf {
    folder.join("holder.sock")
}

#[must_use]
pub fn socket_for_acts_in(folder: &Path) -> PathBuf {
    folder.join("trust.sock")
}

pub fn no_path_is_too_long_in(folder: &Path) -> Result<(), Failure> {
    let length = [socket_for_viewers_in(folder), socket_for_acts_in(folder)]
        .iter()
        .map(|path| path.as_os_str().as_bytes().len())
        .max()
        .unwrap_or_default();
    if length > MOST_BYTES_OF_A_SOCKET_PATH {
        return Err(Failure::SocketPathTooLong(length));
    }
    Ok(())
}

pub fn lock_in(folder: &Path) -> Result<File, Failure> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(FOR_ITS_USER_ALONE)
        .open(folder.join(LOCK))
        .map_err(Failure::NoLock)?;
    match flock(&lock, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(lock),
        Err(Errno::WOULDBLOCK) => Err(Failure::AnotherHolderRuns),
        Err(cause) => Err(Failure::NoLock(cause.into())),
    }
}

pub fn is_a_connection_of(user: u32, stream: &UnixStream) -> bool {
    getsockopt(stream, LocalPeerCred).is_ok_and(|other| other.uid() == user)
}

#[derive(Debug, Default)]
pub struct Entered {
    pub streams: Vec<UnixStream>,
    pub refused: Option<io::Error>,
}

#[derive(Debug)]
pub struct Door {
    listener: UnixListener,
    path: PathBuf,
    user: u32,
    rests_until: Option<Instant>,
}

impl Door {
    pub fn open(path: PathBuf, user: u32) -> io::Result<Self> {
        match fs::remove_file(&path) {
            Err(cause) if cause.kind() != ErrorKind::NotFound => return Err(cause),
            Ok(()) | Err(_) => {}
        }
        let listener = UnixListener::bind(&path)?;
        fs::set_permissions(&path, Permissions::from_mode(FOR_ITS_USER_ALONE))?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            listener,
            path,
            user,
            rests_until: None,
        })
    }

    pub fn handed_on(listener: OwnedFd, path: PathBuf, user: u32) -> Self {
        Self {
            listener: listener.into(),
            path,
            user,
            rests_until: None,
        }
    }

    pub fn rests_until(&self) -> Option<Instant> {
        self.rests_until
    }

    pub fn let_in(&mut self, now: Instant) -> Entered {
        self.rests_until.take_if(|until| now >= *until);
        let mut entered = Entered::default();
        if self.rests_until.is_some() {
            return entered;
        }
        for _ in 0..MOST_TAKEN_A_ROUND {
            match self.listener.accept() {
                Ok((stream, _)) if is_a_connection_of(self.user, &stream) => {
                    entered.streams.push(stream);
                }
                Ok(_) => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => break,
                Err(cause)
                    if [ErrorKind::Interrupted, ErrorKind::ConnectionAborted]
                        .contains(&cause.kind()) => {}
                Err(cause) => {
                    self.rests_until = Some(now + REST_WITHOUT_A_DESCRIPTOR);
                    entered.refused = Some(cause);
                    break;
                }
            }
        }
        entered
    }

    pub fn close(&self) {
        fs::remove_file(&self.path).unwrap_or_else(drop);
    }
}

impl AsFd for Door {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.listener.as_fd()
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;

    use rustix::process::getuid;

    use super::is_a_connection_of;

    #[test]
    fn a_connection_is_of_the_user_of_its_process() {
        let (own, _other) = UnixStream::pair().unwrap();
        let user = getuid().as_raw();
        assert!(is_a_connection_of(user, &own));
        assert!(!is_a_connection_of(user + 1, &own));
    }
}
