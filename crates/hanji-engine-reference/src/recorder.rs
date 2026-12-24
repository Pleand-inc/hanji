mod failure;
mod order;
mod pair;
mod program;
mod screen;

use std::fs::File;
use std::io::{self, Write};
use std::os::fd::AsFd;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::{Errno, read};

pub use failure::Failure;
pub use order::{Command, Order, Wanted};
use pair::Pair;
use program::Program;
pub use program::become_the_program;
use screen::Screen;

const LONGEST_WAIT: Timespec = Timespec {
    tv_sec: 0,
    tv_nsec: 20_000_000,
};
const KEYS_READ_AT_ONCE: usize = 1_024;

struct Recorder {
    screen: Screen,
    pair: Pair,
    input: Vec<u8>,
    takes_keys: bool,
    output: File,
}

pub fn record(wanted: &Wanted) -> Result<(), Failure> {
    let pair = Pair::open(wanted.size).map_err(Failure::NoPair)?;
    let screen = Screen::new(wanted.size).map_err(Failure::Engine)?;
    let output = File::create_new(&wanted.output).map_err(Failure::OutputNotWritten)?;
    let mut program = Program::start(&wanted.command, &pair)?;
    let mut recorder = Recorder {
        screen,
        pair,
        input: Vec::new(),
        takes_keys: true,
        output,
    };
    loop {
        recorder.wait()?;
        let has_ended = program.has_ended()?;
        let printed = recorder.take_the_output()?;
        if has_ended && !printed {
            return program.told_its_end();
        }
        recorder.hand_the_input_on(has_ended)?;
        if !recorder.takes_keys {
            program.has_to_end_soon()?;
        }
    }
}

impl Recorder {
    fn wait(&mut self) -> Result<(), Failure> {
        let keys = io::stdin();
        let for_the_program = if self.input.is_empty() {
            PollFlags::IN
        } else {
            PollFlags::IN | PollFlags::OUT
        };
        let mut waits = vec![PollFd::from_borrowed_fd(
            self.pair.primary(),
            for_the_program,
        )];
        if self.takes_keys {
            waits.push(PollFd::from_borrowed_fd(keys.as_fd(), PollFlags::IN));
        }
        match poll(&mut waits, Some(&LONGEST_WAIT)) {
            Ok(_) | Err(Errno::INTR) => {}
            Err(cause) => return Err(Failure::NoWait(cause.into())),
        }
        if waits.get(1).is_some_and(|keys| !keys.revents().is_empty()) {
            self.take_the_keys()?;
        }
        Ok(())
    }

    fn take_the_keys(&mut self) -> Result<(), Failure> {
        let mut keys = [0; KEYS_READ_AT_ONCE];
        let count =
            read(io::stdin(), &mut keys).map_err(|cause| Failure::KeysNotRead(cause.into()))?;
        self.takes_keys = count > 0;
        self.input
            .extend_from_slice(keys.get(..count).unwrap_or_default());
        Ok(())
    }

    fn take_the_output(&mut self) -> Result<bool, Failure> {
        let bytes = self.pair.read();
        if bytes.is_empty() {
            return Ok(false);
        }
        self.output
            .write_all(&bytes)
            .map_err(Failure::OutputNotWritten)?;
        self.input.extend(self.screen.replies_to(&bytes));
        self.screen
            .show_in(&mut io::stdout().lock())
            .map_err(Failure::ScreenNotShown)?;
        Ok(true)
    }

    fn hand_the_input_on(&mut self, has_ended: bool) -> Result<(), Failure> {
        if has_ended {
            self.input.clear();
            return Ok(());
        }
        let written = self
            .pair
            .write(&self.input)
            .map_err(Failure::InputNotWritten)?;
        self.input.drain(..written);
        Ok(())
    }
}
