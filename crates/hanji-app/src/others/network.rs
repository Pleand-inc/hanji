use std::os::fd::{AsRawFd, OwnedFd};

use nix::errno::Errno;
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use nix::sys::socket::{AddressFamily, MsgFlags, SockFlag, SockType, recv, socket};

use crate::pipe::waiting::Interest;

const BYTES_READ_AT_ONCE: usize = 2_048;
const PLACE_OF_THE_TYPE: usize = 3;
const AN_ADDRESS_CAME: u8 = 0x0c;
const AN_ADDRESS_LEFT: u8 = 0x0d;

#[derive(Debug)]
pub struct NetworkWatch {
    changes: OwnedFd,
}

impl NetworkWatch {
    pub fn begin() -> Result<Self, Errno> {
        let changes = socket(AddressFamily::Route, SockType::Raw, SockFlag::empty(), None)?;
        Self::over(changes)
    }

    pub fn over(changes: OwnedFd) -> Result<Self, Errno> {
        fcntl(&changes, FcntlArg::F_SETFL(OFlag::O_NONBLOCK))?;
        Ok(Self { changes })
    }

    pub fn interest(&self) -> Result<Interest, Errno> {
        Interest::to_read(&self.changes)
    }

    #[must_use]
    pub fn has_changed(&self) -> bool {
        let mut buffer = [0; BYTES_READ_AT_ONCE];
        let mut has_changed = false;
        loop {
            match recv(self.changes.as_raw_fd(), &mut buffer, MsgFlags::empty()) {
                Ok(0) | Err(Errno::EAGAIN) => return has_changed,
                Ok(_) => has_changed |= tells_of_an_address(&buffer),
                Err(Errno::EINTR) => {}
                Err(cause) => {
                    eprintln!("hanji-app: a change of the network was not read: {cause}");
                    return has_changed;
                }
            }
        }
    }
}

fn tells_of_an_address(message: &[u8]) -> bool {
    message
        .get(PLACE_OF_THE_TYPE)
        .is_some_and(|kind| [AN_ADDRESS_CAME, AN_ADDRESS_LEFT].contains(kind))
}

#[cfg(test)]
mod tests {
    use super::tells_of_an_address;

    #[test]
    fn a_message_of_an_address_that_came_or_left_is_a_change_of_the_network() {
        let told: Vec<bool> = [0x0c, 0x0d, 0x01, 0x0e]
            .into_iter()
            .map(|kind| tells_of_an_address(&[0, 0, 5, kind]))
            .collect();
        assert_eq!(told, [true, true, false, false]);
    }
}
