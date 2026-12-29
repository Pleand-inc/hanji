use std::collections::BTreeSet;
use std::io;
use std::os::fd::{AsFd, AsRawFd, RawFd};
use std::time::Duration;

use nix::errno::Errno;
use nix::libc::timespec;
use nix::sys::event::{EvFlags, EventFilter, FilterFlag, KEvent, Kqueue};
use rustix::io::{FdFlags, fcntl_setfd};

use crate::{Awaited, Failure};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Source {
    descriptor: RawFd,
}

impl Source {
    pub(super) fn of(end: &impl AsFd) -> Self {
        Self {
            descriptor: end.as_fd().as_raw_fd(),
        }
    }
}

#[must_use]
#[derive(Debug, Default)]
pub struct Interests {
    events: Vec<KEvent>,
}

impl Interests {
    pub fn wait_to_read(&mut self, source: &impl Awaited) {
        self.once(&source.source(), EventFilter::EVFILT_READ);
    }

    pub fn wait_to_write(&mut self, target: &impl Awaited) {
        self.once(&target.source(), EventFilter::EVFILT_WRITE);
    }

    pub fn extend(&mut self, others: Self) {
        self.events.extend(others.events);
    }

    fn once(&mut self, source: &Source, filter: EventFilter) {
        if let Ok(number) = usize::try_from(source.descriptor) {
            let flags = EvFlags::EV_ADD | EvFlags::EV_ONESHOT;
            self.events.push(KEvent::new(
                number,
                filter,
                flags,
                FilterFlag::empty(),
                0,
                0,
            ));
        }
    }
}

#[derive(Debug, Default)]
pub struct Ready {
    to_read: BTreeSet<RawFd>,
    to_write: BTreeSet<RawFd>,
}

impl Ready {
    fn of(events: &[KEvent]) -> Self {
        let numbers_of = |filter| {
            events
                .iter()
                .filter(|event| event.filter() == Ok(filter))
                .filter_map(|event| RawFd::try_from(event.ident()).ok())
                .collect()
        };
        Self {
            to_read: numbers_of(EventFilter::EVFILT_READ),
            to_write: numbers_of(EventFilter::EVFILT_WRITE),
        }
    }

    pub fn reads(&self, source: &impl Awaited) -> bool {
        self.to_read.contains(&source.source().descriptor)
    }

    pub fn writes(&self, target: &impl Awaited) -> bool {
        self.to_write.contains(&target.source().descriptor)
    }
}

#[derive(Debug)]
pub struct Waiting {
    queue: Kqueue,
}

impl Waiting {
    pub fn new() -> Result<Self, Failure> {
        let queue = Kqueue::new().map_err(io::Error::from)?;
        fcntl_setfd(&queue, FdFlags::CLOEXEC).map_err(io::Error::from)?;
        Ok(Self { queue })
    }

    pub fn until_one_is_ready(
        &self,
        interests: &Interests,
        longest: Option<Duration>,
    ) -> Result<Ready, Failure> {
        let mut events = interests.events.clone();
        match self
            .queue
            .kevent(&interests.events, &mut events, longest.map(time_of))
        {
            Ok(count) => Ok(Ready::of(events.get(..count).unwrap_or_default())),
            Err(Errno::EINTR) => Ok(Ready::default()),
            Err(cause) => Err(io::Error::from(cause).into()),
        }
    }
}

fn time_of(duration: Duration) -> timespec {
    timespec {
        tv_sec: i64::try_from(duration.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(duration.subsec_nanos()),
    }
}
