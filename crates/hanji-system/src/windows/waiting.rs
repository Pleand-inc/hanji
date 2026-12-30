use std::io;
use std::slice;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Select, Sender};

use super::endpoint::Endpoint;
use super::queues::{Arriving, Leaving};
use crate::{Awaited, Failure};

const LONGEST_WAIT: Duration = Duration::from_hours(1);

#[derive(Clone, Debug)]
enum Queue {
    Pieces(Receiver<Vec<u8>>),
    Callers(Receiver<io::Result<Endpoint>>),
    Wakes(Receiver<()>),
    Room(Sender<Vec<u8>>),
}

impl PartialEq for Queue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Pieces(own), Self::Pieces(other)) => own.same_channel(other),
            (Self::Callers(own), Self::Callers(other)) => own.same_channel(other),
            (Self::Wakes(own), Self::Wakes(other)) => own.same_channel(other),
            (Self::Room(own), Self::Room(other)) => own.same_channel(other),
            (Self::Pieces(_) | Self::Callers(_) | Self::Wakes(_) | Self::Room(_), _) => false,
        }
    }
}

impl Queue {
    fn is_ready(&self) -> bool {
        waiting_for(slice::from_ref(self)).try_ready().is_ok()
    }
}

fn waiting_for(queues: &[Queue]) -> Select<'_> {
    let mut select = Select::new();
    for queue in queues {
        match queue {
            Queue::Pieces(pieces) => select.recv(pieces),
            Queue::Callers(callers) => select.recv(callers),
            Queue::Wakes(wakes) => select.recv(wakes),
            Queue::Room(room) => select.send(room),
        };
    }
    select
}

#[derive(Clone, Debug)]
pub struct Source {
    to_read: Option<Queue>,
    to_write: Option<Queue>,
    holds_bytes: bool,
}

impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        self.to_read == other.to_read && self.to_write == other.to_write
    }
}

impl Eq for Source {}

impl Source {
    fn that_is_read(queue: Queue) -> Self {
        Self {
            to_read: Some(queue),
            to_write: None,
            holds_bytes: false,
        }
    }

    pub(super) fn of_nothing() -> Self {
        Self {
            to_read: None,
            to_write: None,
            holds_bytes: false,
        }
    }

    pub(super) fn of_what_arrives(arriving: &Arriving) -> Self {
        Self {
            holds_bytes: arriving.holds_bytes(),
            ..Self::that_is_read(Queue::Pieces(arriving.pieces.clone()))
        }
    }

    pub(super) fn of_what_leaves(leaving: &Leaving) -> Self {
        Self {
            to_read: None,
            to_write: Some(Queue::Room(leaving.room.clone())),
            holds_bytes: false,
        }
    }

    pub(super) fn of_both(arriving: &Arriving, leaving: &Leaving) -> Self {
        Self {
            to_write: Self::of_what_leaves(leaving).to_write,
            ..Self::of_what_arrives(arriving)
        }
    }

    pub(super) fn of_callers(callers: &Receiver<io::Result<Endpoint>>) -> Self {
        Self::that_is_read(Queue::Callers(callers.clone()))
    }

    pub(super) fn of_wakes(wakes: &Receiver<()>) -> Self {
        Self::that_is_read(Queue::Wakes(wakes.clone()))
    }
}

#[must_use]
#[derive(Debug, Default)]
pub struct Interests {
    awaited: Vec<Queue>,
    read_ahead: Vec<Queue>,
}

impl Interests {
    pub fn wait_to_read(&mut self, source: &impl Awaited) {
        let source = source.source();
        if source.holds_bytes {
            self.read_ahead.extend(source.to_read);
        } else {
            self.awaited.extend(source.to_read);
        }
    }

    pub fn wait_to_write(&mut self, target: &impl Awaited) {
        self.awaited.extend(target.source().to_write);
    }

    pub fn extend(&mut self, others: Self) {
        self.awaited.extend(others.awaited);
        self.read_ahead.extend(others.read_ahead);
    }

    fn that_are_ready(&self) -> Vec<Queue> {
        let ready = self.awaited.iter().filter(|queue| queue.is_ready());
        self.read_ahead.iter().chain(ready).cloned().collect()
    }
}

#[derive(Debug, Default)]
pub struct Ready {
    queues: Vec<Queue>,
}

impl Ready {
    fn holds(&self, queue: Option<&Queue>) -> bool {
        queue.is_some_and(|queue| self.queues.contains(queue))
    }

    pub fn reads(&self, source: &impl Awaited) -> bool {
        self.holds(source.source().to_read.as_ref())
    }

    pub fn writes(&self, target: &impl Awaited) -> bool {
        self.holds(target.source().to_write.as_ref())
    }
}

#[derive(Debug)]
pub struct Waiting;

impl Waiting {
    pub fn new() -> Result<Self, Failure> {
        Ok(Self)
    }

    pub fn until_one_is_ready(
        &self,
        interests: &Interests,
        longest: Option<Duration>,
    ) -> Result<Ready, Failure> {
        let until = Instant::now() + longest.unwrap_or(LONGEST_WAIT).min(LONGEST_WAIT);
        loop {
            let queues = interests.that_are_ready();
            let is_over = !queues.is_empty()
                || waiting_for(&interests.awaited)
                    .ready_deadline(until)
                    .is_err();
            if is_over {
                return Ok(Ready { queues });
            }
        }
    }
}
