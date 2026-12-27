use std::fmt::Write as _;
use std::fs;
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, TryRecvError, bounded};
use interprocess::ConnectWaitMode;
use interprocess::os::windows::ToWtf16;
use interprocess::os::windows::named_pipe::{
    DuplexPipeStream, PipeListener, PipeListenerOptions, pipe_mode::Bytes,
};
use interprocess::os::windows::security_descriptor::SecurityDescriptor;

use super::endpoint::{Endpoint, NameOfAPipe};
use super::files::emptied_for_its_user;
use super::rights;
use super::user::User;
use super::waiting::Source;
use crate::{Awaited, Caller, Failure};

const BEFORE_THE_NUMBER: &str = r"\\.\pipe\hanji-";
const RANDOM_BYTES_OF_A_NAME: usize = 16;
const BYTES_THAT_A_PIPE_HOLDS: u32 = 64 * 1_024;
const MOST_CALLERS_THAT_WAIT: usize = 16;

#[derive(Debug)]
pub struct Listener {
    callers: Receiver<io::Result<Endpoint>>,
    closes: Sender<()>,
    pipe: String,
    place: PathBuf,
}

fn drawn_name() -> io::Result<String> {
    let mut number = [0; RANDOM_BYTES_OF_A_NAME];
    getrandom::fill(&mut number)?;
    let mut name = BEFORE_THE_NUMBER.to_owned();
    for byte in number {
        write!(name, "{byte:02x}").map_err(io::Error::other)?;
    }
    Ok(name)
}

fn pipe_of(user: User, name: &str) -> io::Result<PipeListener<Bytes, Bytes>> {
    let rights = rights::of_a_pipe(user);
    let rights = rights.to_wtf_16().map_err(io::Error::other)?;
    PipeListenerOptions::new()
        .path(name)
        .security_descriptor(Some(SecurityDescriptor::deserialize(&rights)?))
        .input_buffer_size_hint(BYTES_THAT_A_PIPE_HOLDS)
        .output_buffer_size_hint(BYTES_THAT_A_PIPE_HOLDS)
        .create_duplex()
}

fn take_callers(
    pipe: &PipeListener<Bytes, Bytes>,
    found: &Sender<io::Result<Endpoint>>,
    was_closed: &Receiver<()>,
) {
    loop {
        let caller = pipe.accept();
        if was_closed.try_recv() != Err(TryRecvError::Empty) {
            return;
        }
        let endpoint = caller.and_then(|stream| Endpoint::over(stream).map_err(io::Error::from));
        if found.send(endpoint).is_err() {
            return;
        }
    }
}

fn tell_the_name(place: &Path, name: &str) -> Result<(), Failure> {
    let told = NameOfAPipe {
        name: name.to_owned(),
        process: process::id(),
    };
    let before_it_is_whole = place.with_added_extension("new");
    emptied_for_its_user(&before_it_is_whole)?.write_all(told.written().as_bytes())?;
    fs::rename(before_it_is_whole, place)?;
    Ok(())
}

impl Listener {
    pub fn takes_the_place(_place: &Path) -> Result<(), Failure> {
        Ok(())
    }

    pub fn open(place: PathBuf, user: User) -> Result<Self, Failure> {
        let name = drawn_name()?;
        let pipe = pipe_of(user, &name)?;
        let (found, callers) = bounded(MOST_CALLERS_THAT_WAIT);
        let (closes, was_closed) = bounded(1);
        thread::Builder::new()
            .name("pipe-listener".to_owned())
            .spawn(move || take_callers(&pipe, &found, &was_closed))?;
        let listener = Self {
            callers,
            closes,
            pipe: name,
            place,
        };
        tell_the_name(&listener.place, &listener.pipe)?;
        Ok(listener)
    }

    pub fn next_caller(&self) -> Result<Caller, Failure> {
        match self.callers.try_recv() {
            Ok(Ok(endpoint)) => Ok(Caller::LetIn(endpoint)),
            Ok(Err(cause)) => Err(cause.into()),
            Err(TryRecvError::Empty) => Ok(Caller::Nobody),
            Err(TryRecvError::Disconnected) => Err(io::Error::from(ErrorKind::BrokenPipe).into()),
        }
    }

    pub fn close(&self) {
        fs::remove_file(&self.place).unwrap_or_else(drop);
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.closes.try_send(()).unwrap_or_else(drop);
        let last_caller = DuplexPipeStream::<Bytes>::connect_by_path_with_wait_mode(
            self.pipe.as_str(),
            ConnectWaitMode::Timeout(Duration::ZERO),
        );
        drop(last_caller);
    }
}

impl Awaited for Listener {
    fn source(&self) -> Source {
        Source::of_callers(&self.callers)
    }
}
