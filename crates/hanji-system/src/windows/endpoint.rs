use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, bounded};
use interprocess::ConnectWaitMode;
use interprocess::os::windows::named_pipe::{DuplexPipeStream, pipe_mode::Bytes};

use super::frames::{read_pieces, write_pieces};
use super::queues::{Arriving, Leaving, queue};
use super::waiting::Source;
use crate::{Awaited, Failure, Received};

const LONGEST_WAIT_FOR_ROOM: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub struct Endpoint {
    arriving: Arriving,
    leaving: Leaving,
    still_writes: Receiver<()>,
}

pub(super) struct NameOfAPipe {
    pub name: String,
    pub process: u32,
}

impl NameOfAPipe {
    pub(super) fn written(&self) -> String {
        format!("{}\n{}\n", self.name, self.process)
    }

    fn read(text: &str) -> Option<Self> {
        let (name, process) = text.trim_end().split_once('\n')?;
        Some(Self {
            name: name.to_owned(),
            process: process.parse().ok()?,
        })
    }

    fn connect(&self) -> io::Result<DuplexPipeStream<Bytes>> {
        let stream = DuplexPipeStream::connect_by_path_with_wait_mode(
            self.name.as_str(),
            ConnectWaitMode::Timeout(LONGEST_WAIT_FOR_ROOM),
        )?;
        if stream.server_process_id()? == self.process {
            Ok(stream)
        } else {
            Err(ErrorKind::ConnectionRefused.into())
        }
    }
}

impl Endpoint {
    fn with(pieces: Receiver<Vec<u8>>, room: Sender<Vec<u8>>, still_writes: Receiver<()>) -> Self {
        Self {
            arriving: Arriving::from(pieces),
            leaving: Leaving { room },
            still_writes,
        }
    }

    pub fn pair() -> Result<(Self, Self), Failure> {
        let (to_the_other, from_the_one) = queue();
        let (to_the_one, from_the_other) = queue();
        let (_, nothing_writes) = bounded(0);
        Ok((
            Self::with(from_the_other, to_the_other, nothing_writes.clone()),
            Self::with(from_the_one, to_the_one, nothing_writes),
        ))
    }

    pub fn connect(place: &Path) -> Result<Self, Failure> {
        let text = fs::read_to_string(place)?;
        let named = NameOfAPipe::read(&text)
            .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "the file names no pipe"))?;
        Self::over(named.connect()?)
    }

    pub(super) fn over(stream: DuplexPipeStream<Bytes>) -> Result<Self, Failure> {
        let (from, to) = stream.split();
        let (came, pieces) = queue();
        let (room, goes) = queue();
        let (writes, still_writes) = bounded(0);
        thread::Builder::new()
            .name("pipe-reader".to_owned())
            .spawn(move || read_pieces(from, &came))?;
        thread::Builder::new()
            .name("pipe-writer".to_owned())
            .spawn(move || {
                write_pieces(&goes, to);
                drop(writes);
            })?;
        Ok(Self::with(pieces, room, still_writes))
    }

    pub fn receive(&mut self, buffer: &mut [u8]) -> Result<Received, Failure> {
        Ok(self.arriving.receive(buffer))
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<usize, Failure> {
        self.leaving.send(bytes)
    }

    pub fn close_once_it_has_sent(self, by: Instant) {
        drop(self.leaving);
        self.still_writes.recv_deadline(by).unwrap_or_else(drop);
    }
}

impl Awaited for Endpoint {
    fn source(&self) -> Source {
        Source::of_both(&self.arriving, &self.leaving)
    }
}
