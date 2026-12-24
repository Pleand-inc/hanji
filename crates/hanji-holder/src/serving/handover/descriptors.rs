use std::io::{self, ErrorKind, IoSlice, IoSliceMut};
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::net::UnixStream;

use rustix::cmsg_space;
use rustix::io::{Errno, FdFlags, fcntl_setfd};
use rustix::net::{
    RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SendAncillaryBuffer,
    SendAncillaryMessage, SendFlags, recvmsg, sendmsg,
};

const MOST_A_MESSAGE: usize = 64;
const A_BYTE_THAT_CARRIES_THEM: [u8; 1] = [0];

pub fn laid_ready(descriptors: &[BorrowedFd<'_>]) -> io::Result<UnixStream> {
    let (gives, takes) = UnixStream::pair()?;
    gives.set_nonblocking(true)?;
    let and_itself_at_the_end = [descriptors, &[takes.as_fd()]].concat();
    for some in and_itself_at_the_end.chunks(MOST_A_MESSAGE) {
        let mut space = [MaybeUninit::uninit(); cmsg_space!(ScmRights(MOST_A_MESSAGE))];
        let mut control = SendAncillaryBuffer::new(&mut space);
        if !control.push(SendAncillaryMessage::ScmRights(some)) {
            return Err(ErrorKind::InvalidInput.into());
        }
        let bytes = [IoSlice::new(&A_BYTE_THAT_CARRIES_THEM)];
        sendmsg(&gives, &bytes, &mut control, SendFlags::empty())?;
    }
    Ok(takes)
}

pub fn taken_from(stream: &UnixStream) -> io::Result<Vec<OwnedFd>> {
    let mut taken = Vec::new();
    loop {
        let mut space = [MaybeUninit::uninit(); cmsg_space!(ScmRights(MOST_A_MESSAGE))];
        let mut control = RecvAncillaryBuffer::new(&mut space);
        let mut byte = A_BYTE_THAT_CARRIES_THEM;
        let mut bytes = [IoSliceMut::new(&mut byte)];
        let received = match recvmsg(stream, &mut bytes, &mut control, RecvFlags::empty()) {
            Ok(received) => received,
            Err(Errno::INTR) => continue,
            Err(cause) => return Err(cause.into()),
        };
        for message in control.drain() {
            if let RecvAncillaryMessage::ScmRights(descriptors) = message {
                for descriptor in descriptors {
                    fcntl_setfd(&descriptor, FdFlags::CLOEXEC)?;
                    taken.push(descriptor);
                }
            }
        }
        if received.bytes == 0 {
            let itself = taken.pop();
            drop(itself);
            return Ok(taken);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs::{self, File};
    use std::io::{ErrorKind, Read};
    use std::os::fd::AsFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::process;
    use std::thread;
    use std::time::Duration;

    use rustix::fs::fstat;
    use rustix::io::{FdFlags, fcntl_getfd};

    use super::{MOST_A_MESSAGE, laid_ready, taken_from};

    const SOCKETS_THAT_CLOSE: usize = 20;
    const BETWEEN_TWO_ENDS: Duration = Duration::from_millis(5);

    #[test]
    fn a_listener_that_only_lies_ready_is_heard_after_other_sockets_closed() {
        let path = env::temp_dir().join(format!("hanji-lies-ready-{}", process::id()));
        let listener = UnixListener::bind(&path).unwrap();
        let lies_ready = laid_ready(&[listener.as_fd()]).unwrap();
        drop(listener);
        for _ in 0..SOCKETS_THAT_CLOSE {
            drop(UnixStream::pair().unwrap());
            thread::sleep(BETWEEN_TWO_ENDS);
        }
        let taken = taken_from(&lies_ready).unwrap();
        let listener = UnixListener::from(taken.into_iter().next().unwrap());
        let _caller = UnixStream::connect(&path).unwrap();
        let (mut heard, _) = listener.accept().unwrap();
        fs::remove_file(&path).unwrap();
        heard.set_nonblocking(true).unwrap();
        assert_eq!(
            heard.read(&mut [0]).unwrap_err().kind(),
            ErrorKind::WouldBlock
        );
    }

    #[test]
    fn more_descriptors_than_one_message_holds_come_in_their_order_and_close_at_an_exec() {
        let files =
            ["/dev/null", "/dev/zero", "/dev/urandom"].map(|path| File::open(path).unwrap());
        let given = (0..=2 * MOST_A_MESSAGE)
            .map(|place| files[place % files.len()].as_fd())
            .collect::<Vec<_>>();
        let taken = taken_from(&laid_ready(&given).unwrap()).unwrap();
        let devices = |stat: rustix::fs::Stat| stat.st_rdev;
        assert_eq!(
            taken
                .iter()
                .map(|end| devices(fstat(end).unwrap()))
                .collect::<Vec<_>>(),
            given
                .iter()
                .map(|end| devices(fstat(end).unwrap()))
                .collect::<Vec<_>>()
        );
        assert!(
            taken
                .iter()
                .all(|end| fcntl_getfd(end).unwrap() == FdFlags::CLOEXEC)
        );
    }
}
