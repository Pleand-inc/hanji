use std::os::fd::{AsFd, AsRawFd};
use std::time::Duration;

use nix::errno::Errno;
use nix::libc::timespec;
use nix::sys::event::{EvFlags, EventFilter, FilterFlag, KEvent, Kqueue};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Interest {
    event: KEvent,
}

impl Interest {
    pub fn to_read(source: &impl AsFd) -> Result<Self, Errno> {
        Self::once(source, EventFilter::EVFILT_READ)
    }

    pub fn to_write(target: &impl AsFd) -> Result<Self, Errno> {
        Self::once(target, EventFilter::EVFILT_WRITE)
    }

    fn once(end: &impl AsFd, filter: EventFilter) -> Result<Self, Errno> {
        let Ok(number) = usize::try_from(end.as_fd().as_raw_fd()) else {
            return Err(Errno::EBADF);
        };
        let flags = EvFlags::EV_ADD | EvFlags::EV_ONESHOT;
        Ok(Self {
            event: KEvent::new(number, filter, flags, FilterFlag::empty(), 0, 0),
        })
    }
}

#[derive(Debug)]
pub struct Waiting {
    queue: Kqueue,
}

impl Waiting {
    pub fn new() -> Result<Self, Errno> {
        Kqueue::new().map(|queue| Self { queue })
    }

    pub fn until_one_is_ready(
        &self,
        interests: &[Interest],
        longest: Option<Duration>,
    ) -> Result<(), Errno> {
        let changes: Vec<KEvent> = interests.iter().map(|interest| interest.event).collect();
        let mut events = changes.clone();
        match self
            .queue
            .kevent(&changes, &mut events, longest.map(time_of))
        {
            Ok(_) | Err(Errno::EINTR) => Ok(()),
            Err(cause) => Err(cause),
        }
    }
}

fn time_of(duration: Duration) -> timespec {
    timespec {
        tv_sec: i64::try_from(duration.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(duration.subsec_nanos()),
    }
}
