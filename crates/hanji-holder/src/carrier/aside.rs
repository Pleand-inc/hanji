use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

#[derive(Debug)]
pub enum Standing<Outcome> {
    Working,
    Done(Outcome),
    Lost,
}

#[derive(Debug)]
pub struct Aside<Outcome> {
    outcomes: Receiver<Outcome>,
    is_read_at_the_end: UnixStream,
}

impl<Outcome: Send + 'static> Aside<Outcome> {
    pub fn begin(name: &str, work: impl FnOnce() -> Outcome + Send + 'static) -> io::Result<Self> {
        let (outcome, outcomes) = channel();
        let (is_read_at_the_end, open_until_the_end) = UnixStream::pair()?;
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                outcome.send(work()).unwrap_or_else(drop);
                drop(open_until_the_end);
            })?;
        Ok(Self {
            outcomes,
            is_read_at_the_end,
        })
    }

    #[must_use]
    pub fn standing(&self) -> Standing<Outcome> {
        match self.outcomes.try_recv() {
            Ok(outcome) => Standing::Done(outcome),
            Err(TryRecvError::Empty) => Standing::Working,
            Err(TryRecvError::Disconnected) => Standing::Lost,
        }
    }
}

impl<Outcome> AsFd for Aside<Outcome> {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.is_read_at_the_end.as_fd()
    }
}
