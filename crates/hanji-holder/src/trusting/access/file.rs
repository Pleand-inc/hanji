use std::io::{self, Write};
use std::num::NonZeroU64;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, SyncSender};
use std::time::SystemTime;

use hanji_protocol::trust::LogOfAccess;
use serde::Serialize;

use super::{AccessEvent, Who};
use crate::records::utc::text_of;
use crate::records::{Disk, SystemDisk};

const MOST_BYTES_OF_A_FILE: u64 = 1024 * 1024;
const NO_RECORD_HOLDS_IT: &str = "no record holds this device";

#[derive(Debug)]
pub struct Line {
    pub time: SystemTime,
    pub event: AccessEvent,
    pub who: Option<Who>,
    pub reason: String,
    pub count: u64,
    pub dropped_before: u64,
}

#[derive(Debug)]
pub enum Job {
    Write(Box<Line>),
    Tell(SyncSender<()>),
}

#[derive(Serialize)]
struct Written {
    time: String,
    event: AccessEvent,
    #[serde(skip_serializing_if = "Option::is_none")]
    device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unknown: Option<&'static str>,
    reason: String,
    count: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    dropped_before: Option<NonZeroU64>,
}

fn in_hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0xF])
        .filter_map(|digit| char::from_digit(digit.into(), 16))
        .collect()
}

fn bytes_of(line: &Line, dropped: u64) -> io::Result<Vec<u8>> {
    let who = line.who.as_ref();
    let name = who.and_then(|who| who.name.clone());
    let is_unknown = who.is_some() && name.is_none();
    let mut bytes = serde_json::to_vec(&Written {
        time: text_of(line.time),
        event: line.event,
        device: who.map(|who| in_hexadecimal(who.identity.bytes())),
        name,
        unknown: is_unknown.then_some(NO_RECORD_HOLDS_IT),
        reason: line.reason.clone(),
        count: line.count,
        dropped_before: NonZeroU64::new(dropped),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

#[derive(Debug)]
pub struct AccessFile {
    path: PathBuf,
    disk: SystemDisk,
    dropped: u64,
}

impl AccessFile {
    pub const fn at(path: PathBuf) -> Self {
        Self {
            path,
            disk: SystemDisk,
            dropped: 0,
        }
    }

    fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        let length = self.disk.length(&self.path)?.unwrap_or(0);
        let added = u64::try_from(bytes.len()).map_err(io::Error::other)?;
        if length > 0 && length.saturating_add(added) > MOST_BYTES_OF_A_FILE {
            let older = self.path.with_added_extension("1");
            self.disk.rename(&self.path, &older)?;
        }
        self.disk.append(&self.path, bytes)
    }

    pub fn write(&mut self, line: &Line) -> LogOfAccess {
        let dropped = self.dropped.saturating_add(line.dropped_before);
        let written = bytes_of(line, dropped).and_then(|bytes| self.append(&bytes));
        if written.is_ok() {
            self.dropped = 0;
            LogOfAccess::Written
        } else {
            self.dropped = dropped.saturating_add(1);
            LogOfAccess::LinesAreDropped
        }
    }

    pub fn write_all(
        mut self,
        (jobs, tells, mut tells_it): (Receiver<Job>, Sender<LogOfAccess>, UnixStream),
    ) {
        for job in jobs {
            match job {
                Job::Write(line) => {
                    tells.send(self.write(&line)).unwrap_or_else(drop);
                    tells_it.write(&[0]).map_or_else(drop, drop);
                }
                Job::Tell(is_done) => is_done.send(()).unwrap_or_else(drop),
            }
        }
    }
}
