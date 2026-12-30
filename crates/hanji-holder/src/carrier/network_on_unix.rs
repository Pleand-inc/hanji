use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};

use nix::errno::Errno;
use nix::sys::socket::{AddressFamily, MsgFlags, SockFlag, SockType, recv, socket};
use rustix::fs::{OFlags, fcntl_setfl};
use rustix::io::{FdFlags, fcntl_setfd};

const BYTES_READ_AT_ONCE: usize = 2_048;
const PLACE_OF_THE_TYPE: usize = 3;
const AN_ADDRESS_CAME: u8 = 0x0c;
const AN_ADDRESS_LEFT: u8 = 0x0d;

#[derive(Debug)]
pub struct NetworkWatch {
    messages: OwnedFd,
}

impl NetworkWatch {
    pub fn begin() -> io::Result<Self> {
        let messages = socket(AddressFamily::Route, SockType::Raw, SockFlag::empty(), None)?;
        Self::over(messages)
    }

    pub fn over(messages: OwnedFd) -> io::Result<Self> {
        fcntl_setfd(&messages, FdFlags::CLOEXEC)?;
        fcntl_setfl(&messages, OFlags::NONBLOCK)?;
        Ok(Self { messages })
    }

    pub fn has_changed(&mut self) -> io::Result<bool> {
        let mut buffer = [0; BYTES_READ_AT_ONCE];
        let mut has_changed = false;
        loop {
            match recv(self.messages.as_raw_fd(), &mut buffer, MsgFlags::empty()) {
                Ok(0) | Err(Errno::EAGAIN) => return Ok(has_changed),
                Ok(_) => has_changed |= tells_of_an_address(&buffer),
                Err(Errno::EINTR) => {}
                Err(cause) => return Err(cause.into()),
            }
        }
    }
}

impl AsFd for NetworkWatch {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.messages.as_fd()
    }
}

fn tells_of_an_address(message: &[u8]) -> bool {
    message
        .get(PLACE_OF_THE_TYPE)
        .is_some_and(|kind| [AN_ADDRESS_CAME, AN_ADDRESS_LEFT].contains(kind))
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixDatagram;

    use super::NetworkWatch;

    #[test]
    fn a_message_of_an_address_that_came_or_left_is_a_change_of_the_network() {
        let (system, messages) = UnixDatagram::pair().unwrap();
        let mut watch = NetworkWatch::over(messages.into()).unwrap();
        assert!(!watch.has_changed().unwrap());
        for (kinds, is_a_change) in [
            (&[0x0c][..], true),
            (&[0x0d], true),
            (&[0x01, 0x0e], false),
            (&[0x0c, 0x01], true),
        ] {
            for kind in kinds {
                system.send(&[4, 0, 5, *kind]).unwrap();
            }
            assert_eq!(watch.has_changed().unwrap(), is_a_change, "{kinds:?}");
        }
        assert!(!watch.has_changed().unwrap());
    }

    #[test]
    fn the_system_lets_a_user_watch_the_network() {
        NetworkWatch::begin().unwrap().has_changed().unwrap();
    }
}
