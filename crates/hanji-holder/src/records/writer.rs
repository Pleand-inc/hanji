use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, TrySendError};
use std::sync::mpsc::{channel, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use crate::log::{Entry, Event, Log, LogFile, SystemError};
use crate::records::content::{Kept, Outcome, Save};
use crate::records::disk::Disk;
use crate::records::failure::Failure;
use crate::records::shelf::Shelf;

const MOST_JOBS_THAT_WAIT: usize = 1024;
const WAIT_FOR_THE_END: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub(crate) enum Job {
    Save(Save),
    Log(Entry),
    TellThatItIsReached(Sender<()>),
    End,
}

#[derive(Debug)]
pub(crate) struct Writer {
    jobs: SyncSender<Job>,
    outcomes: Receiver<Outcome>,
    wakes: UnixStream,
    _keeps_the_wakes_open: UnixStream,
}

impl Writer {
    pub(crate) fn start<D: Disk + Send + 'static>(shelf: Shelf<D>, log: &Path) -> io::Result<Self> {
        let (jobs, jobs_of_the_thread) = sync_channel(MOST_JOBS_THAT_WAIT);
        let (outcomes_of_the_thread, outcomes) = channel();
        let (wakes, waking) = UnixStream::pair()?;
        wakes.set_nonblocking(true)?;
        waking.set_nonblocking(true)?;
        let keeps_the_wakes_open = waking.try_clone()?;
        let worker = Worker {
            shelf,
            log: LogFile::at(log),
            outcomes: outcomes_of_the_thread,
            waking,
            failing: Vec::new(),
        };
        thread::Builder::new()
            .name("disk".to_owned())
            .spawn(move || worker.work(&jobs_of_the_thread))?;
        Ok(Self {
            jobs,
            outcomes,
            wakes,
            _keeps_the_wakes_open: keeps_the_wakes_open,
        })
    }

    pub(crate) fn log(&self) -> Log {
        Log::over(self.jobs.clone())
    }

    pub(crate) fn give(&self, job: Job) -> Result<(), Failure> {
        self.jobs.try_send(job).map_err(|refused| match refused {
            TrySendError::Full(_) => Failure::TooMuchWaits,
            TrySendError::Disconnected(_) => Failure::ThreadEnded,
        })
    }

    pub(crate) fn outcomes(&mut self) -> io::Result<Vec<Outcome>> {
        self.drain_the_wakes()?;
        Ok(self.outcomes.try_iter().collect())
    }

    pub(crate) fn does_all_that_was_given(&self, within: Duration) -> Result<(), Failure> {
        let (tells, told) = channel();
        self.give(Job::TellThatItIsReached(tells))?;
        match told.recv_timeout(within) {
            Ok(()) => Ok(()),
            Err(RecvTimeoutError::Disconnected) => Err(Failure::ThreadEnded),
            Err(RecvTimeoutError::Timeout) => Err(Failure::NotEndedInTime),
        }
    }

    pub(crate) fn end(&self, within: Duration) -> Result<(), Failure> {
        let last = Instant::now() + within;
        self.give(Job::End)?;
        let mut last_of_the_tabs = Ok(());
        let mut last_of_the_trust = Ok(());
        loop {
            let left = last.saturating_duration_since(Instant::now());
            match self.outcomes.recv_timeout(left) {
                Ok(outcome) => match outcome.kept {
                    Kept::Tabs => last_of_the_tabs = outcome.result,
                    Kept::Trust => last_of_the_trust = outcome.result,
                },
                Err(RecvTimeoutError::Disconnected) => {
                    return last_of_the_tabs.and(last_of_the_trust);
                }
                Err(RecvTimeoutError::Timeout) => return Err(Failure::NotEndedInTime),
            }
        }
    }

    fn drain_the_wakes(&mut self) -> io::Result<()> {
        let mut bytes = [0; 64];
        loop {
            match self.wakes.read(&mut bytes) {
                Ok(0) => return Ok(()),
                Ok(_) => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => return Ok(()),
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) => return Err(cause),
            }
        }
    }
}

impl AsFd for Writer {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.wakes.as_fd()
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.end(WAIT_FOR_THE_END).unwrap_or_else(drop);
    }
}

#[derive(Debug)]
struct Worker<D> {
    shelf: Shelf<D>,
    log: LogFile,
    outcomes: Sender<Outcome>,
    waking: UnixStream,
    failing: Vec<Kept>,
}

impl<D: Disk> Worker<D> {
    fn work(mut self, jobs: &Receiver<Job>) {
        for job in jobs {
            match job {
                Job::Save(save) => {
                    let outcome = self.shelf.save(save);
                    self.log_a_change_of_the_standing(&outcome);
                    if !self.tell(outcome) {
                        return;
                    }
                }
                Job::Log(entry) => self.log.write(self.shelf.disk(), entry),
                Job::TellThatItIsReached(waits) => waits.send(()).unwrap_or_else(drop),
                Job::End => return,
            }
        }
    }

    fn log_a_change_of_the_standing(&mut self, outcome: &Outcome) {
        let kept = outcome.kept;
        let was_failing = self.failing.contains(&kept);
        if outcome.set_aside.is_some() {
            self.log_now(Event::SetAside);
        }
        match (&outcome.result, was_failing) {
            (Ok(()), true) => {
                self.failing.retain(|failing| *failing != kept);
                self.log_now(Event::Saved { kept });
            }
            (Err(failure), false) => {
                self.failing.push(kept);
                self.log_now(Event::NotSaved {
                    kept,
                    error: failure.of_the_system().map(SystemError::from),
                });
            }
            (Ok(()), false) | (Err(_), true) => {}
        }
    }

    fn log_now(&mut self, event: Event) {
        self.log.write(self.shelf.disk(), Entry::of_now(event));
    }

    fn tell(&mut self, outcome: Outcome) -> bool {
        self.outcomes.send(outcome).is_ok()
            && match self.waking.write_all(&[0]) {
                Ok(()) => true,
                Err(cause) => cause.kind() == ErrorKind::WouldBlock,
            }
    }
}
