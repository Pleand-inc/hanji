mod file;
mod refusals;

use std::io::{self, Read};
use std::mem;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, channel, sync_channel};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use hanji_protocol::trust::LogOfAccess;
use hanji_trust::DeviceId;
use serde::Serialize;

use file::{AccessFile, Job, Line};
use refusals::Refusals;

const MOST_LINES_THAT_WAIT: usize = 2_048;
const LONGEST_END: Duration = Duration::from_millis(300);

#[must_use]
pub fn access_log_beside(log: &Path) -> PathBuf {
    log.with_file_name("access.log")
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccessEvent {
    KeysMade,
    PairingStarted,
    PairingEnded,
    GroupFounded,
    GroupJoined,
    DeviceApproved,
    AdministratorMade,
    PlaceRenewed,
    DeviceRemoved,
    StatementOfAnUnknownKind,
    LetIn,
    TakenOffTheList,
    OpenedToOtherDevices,
    ClosedToOtherDevices,
    ChannelOpened,
    ChannelEnded,
    ChannelRefused,
    ActRefused,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Who {
    pub identity: DeviceId,
    pub name: Option<String>,
}

#[derive(Debug)]
pub struct Access {
    jobs: SyncSender<Job>,
    told: Receiver<LogOfAccess>,
    is_told: UnixStream,
    dropped: u64,
    stands: LogOfAccess,
    refusals: Refusals,
}

impl Access {
    pub fn begin(path: PathBuf) -> io::Result<Self> {
        let (jobs, to_do) = sync_channel(MOST_LINES_THAT_WAIT);
        let (tells, told) = channel();
        let (is_told, tells_it) = UnixStream::pair()?;
        is_told.set_nonblocking(true)?;
        tells_it.set_nonblocking(true)?;
        thread::Builder::new()
            .name("access".to_owned())
            .spawn(move || AccessFile::at(path).write_all((to_do, tells, tells_it)))?;
        Ok(Self {
            jobs,
            told,
            is_told,
            dropped: 0,
            stands: LogOfAccess::Written,
            refusals: Refusals::default(),
        })
    }

    fn hand_over(&mut self, line: Line) {
        let line = Line {
            dropped_before: line.dropped_before.saturating_add(self.dropped),
            ..line
        };
        let taken = self.jobs.try_send(Job::Write(Box::new(line)));
        self.dropped = if taken.is_ok() {
            0
        } else {
            self.stands = LogOfAccess::LinesAreDropped;
            self.dropped.saturating_add(1)
        };
    }

    pub fn write(&mut self, event: AccessEvent, (who, reason): (Option<Who>, String)) {
        self.hand_over(Line {
            time: SystemTime::now(),
            event,
            who,
            reason,
            count: 1,
            dropped_before: 0,
        });
    }

    pub fn refused(&mut self, (event, who): (AccessEvent, Who), (reason, now): (String, Instant)) {
        self.refusals.count((event, who), (reason, now));
    }

    pub fn time_passes(&mut self, now: Instant) {
        for line in self.refusals.due_at(now) {
            self.hand_over(line);
        }
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<Instant> {
        self.refusals.next_is_due_at()
    }

    pub fn hear(&mut self) -> bool {
        let before = self.stands;
        let mut bytes = [0; 64];
        while self.is_told.read(&mut bytes).is_ok_and(|count| count > 0) {}
        if let Some(last) = self.told.try_iter().last() {
            self.stands = last;
        }
        before != self.stands
    }

    #[must_use]
    pub const fn stands(&self) -> LogOfAccess {
        self.stands
    }

    pub fn write_what_waits(&mut self) {
        for line in mem::take(&mut self.refusals).all() {
            self.hand_over(line);
        }
        let (is_done, done) = sync_channel(1);
        if self.jobs.try_send(Job::Tell(is_done)).is_ok() {
            done.recv_timeout(LONGEST_END).unwrap_or_default();
        }
    }
}

impl Drop for Access {
    fn drop(&mut self) {
        self.write_what_waits();
    }
}

impl AsFd for Access {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.is_told.as_fd()
    }
}
