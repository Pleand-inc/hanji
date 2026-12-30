use std::io;
use std::num::NonZeroU64;
use std::panic::{self, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;
use std::time::SystemTime;

use hanji_system::places::logs_of_hanji_in;
use serde::Serialize;

use crate::records::utc::text_of;
use crate::records::writer::Job;
use crate::records::{Disk, Kept};

const MOST_BYTES_OF_A_FILE: u64 = 1024 * 1024;

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Event {
    HolderStarted {
        version: &'static str,
        process: u32,
    },
    HolderEnded {
        version: &'static str,
        status: u8,
    },
    ProgramStarted {
        process: u32,
    },
    ProgramEnded {
        process: u32,
        end: End,
    },
    ViewerAttached {
        viewer: u64,
    },
    ViewerLeft {
        viewer: u64,
    },
    RequestFailed {
        result: &'static str,
        error: Option<SystemError>,
    },
    LimitReached {
        limit: &'static str,
    },
    TextTaken {
        session: String,
        bytes: usize,
    },
    EngineFailed {
        terminal: u64,
    },
    Handover {
        version: &'static str,
        step: HandoverStep,
    },
    FolderNotOwned,
    SocketPathTooLong {
        length: usize,
    },
    NotSaved {
        kept: Kept,
        error: Option<SystemError>,
    },
    Saved {
        kept: Kept,
    },
    SetAside,
    CaffeinateNotStarted {
        error: SystemError,
    },
    NotKeptAwake {
        error: SystemError,
    },
    Panicked {
        file: String,
        line: u32,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum End {
    Status(i32),
    Signal(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum HandoverStep {
    Asked,
    Refused(&'static str),
    StateWritten,
    TrialSucceeded,
    PlaceGivenUp,
    NewVersionNotStarted,
    TookOver,
    ScreenLost,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct SystemError {
    number: Option<i32>,
    text: String,
}

impl From<&io::Error> for SystemError {
    fn from(error: &io::Error) -> Self {
        let number = error.raw_os_error();
        Self {
            number,
            text: number.map_or_else(
                || error.kind().to_string(),
                |number| io::Error::from_raw_os_error(number).to_string(),
            ),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Entry {
    time: SystemTime,
    event: Event,
    dropped_before: u64,
}

impl Entry {
    pub(crate) fn of_now(event: Event) -> Self {
        Self {
            time: SystemTime::now(),
            event,
            dropped_before: 0,
        }
    }
}

#[derive(Debug)]
pub struct Log {
    jobs: SyncSender<Job>,
    dropped: u64,
}

impl Log {
    pub(crate) fn over(jobs: SyncSender<Job>) -> Self {
        Self { jobs, dropped: 0 }
    }

    pub fn write(&mut self, event: Event) {
        let entry = Entry {
            dropped_before: self.dropped,
            ..Entry::of_now(event)
        };
        self.dropped = match self.jobs.try_send(Job::Log(entry)) {
            Ok(()) => 0,
            Err(_) => self.dropped.saturating_add(1),
        };
    }

    pub fn take_the_panics_of_the_program(&self) {
        let jobs = self.jobs.clone();
        panic::set_hook(Box::new(move |panic| {
            jobs.try_send(Job::Log(Entry::of_now(event_of(panic))))
                .unwrap_or_else(drop);
        }));
    }
}

fn event_of(panic: &PanicHookInfo<'_>) -> Event {
    panic.location().map_or_else(
        || Event::Panicked {
            file: String::new(),
            line: 0,
        },
        |place| Event::Panicked {
            file: place.file().to_owned(),
            line: place.line(),
        },
    )
}

#[must_use]
pub fn log_in(home: &Path) -> PathBuf {
    logs_of_hanji_in(home).join("holder.log")
}

#[derive(Serialize)]
struct Line {
    time: String,
    #[serde(flatten)]
    event: Event,
    #[serde(skip_serializing_if = "Option::is_none")]
    dropped_before: Option<NonZeroU64>,
}

#[derive(Debug)]
pub(crate) struct LogFile {
    path: PathBuf,
    dropped: u64,
}

impl LogFile {
    pub(crate) fn at(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            dropped: 0,
        }
    }

    pub(crate) fn write(&mut self, disk: &mut impl Disk, entry: Entry) {
        let dropped = self.dropped.saturating_add(entry.dropped_before);
        let line = Line {
            time: text_of(entry.time),
            event: entry.event,
            dropped_before: NonZeroU64::new(dropped),
        };
        self.dropped = match self.append(disk, &line) {
            Ok(()) => 0,
            Err(_) => dropped.saturating_add(1),
        };
    }

    fn append(&self, disk: &mut impl Disk, line: &Line) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(line)?;
        bytes.push(b'\n');
        let length = disk.length(&self.path)?.unwrap_or(0);
        let added = u64::try_from(bytes.len()).map_err(io::Error::other)?;
        if length > 0 && length.saturating_add(added) > MOST_BYTES_OF_A_FILE {
            disk.rename(&self.path, &self.path.with_added_extension("1"))?;
        }
        disk.append(&self.path, &bytes)
    }
}
