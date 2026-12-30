use std::io::{self, ErrorKind};
use std::thread;

use conpty_oxide::{PtyController, SessionOptions};
use crossbeam_channel::{Receiver, Sender};
use winconsole::console::set_ctrl_handler;

use super::command::command_of;
use super::keeper::{Keeper, write_until_the_hang_up};
use super::process::{Group, Order};
use super::queues::{Arriving, Leaving, queue, read_to_the_end};
use super::waiting::Source;
use crate::{Awaited, Failure, Invocation, Output, Received, Size, Started, Waker};

const MOST_READ_A_ROUND: usize = 64 * 1_024;
const PIECE: usize = 4 * 1_024;
const MOST_OF_A_SIDE: u16 = 32_767;

#[derive(Debug)]
struct EndsOfTheProgram {
    printed: Sender<Vec<u8>>,
    typed: Receiver<Vec<u8>>,
}

#[derive(Debug)]
pub struct PseudoTerminal {
    size: Size,
    arriving: Arriving,
    leaving: Leaving,
    for_the_program: Option<EndsOfTheProgram>,
    controller: Option<PtyController>,
}

fn told_by(cause: &conpty_oxide::Error) -> io::Error {
    cause
        .io_error()
        .and_then(io::Error::raw_os_error)
        .map_or_else(
            || io::Error::other(cause.to_string()),
            io::Error::from_raw_os_error,
        )
}

fn console_of(size: Size) -> Result<conpty_oxide::Size, Failure> {
    conpty_oxide::Size::try_new(
        size.columns.clamp(1, MOST_OF_A_SIDE),
        size.rows.clamp(1, MOST_OF_A_SIDE),
    )
    .map_err(|cause| told_by(&cause).into())
}

fn let_programs_hear_control_and_c() -> Result<(), Failure> {
    set_ctrl_handler(None, false).map_err(|cause| io::Error::other(cause).into())
}

impl PseudoTerminal {
    pub fn open(size: Size) -> Result<Self, Failure> {
        let (printed, pieces) = queue();
        let (room, typed) = queue();
        Ok(Self {
            size,
            arriving: Arriving::from(pieces),
            leaving: Leaving { room },
            for_the_program: Some(EndsOfTheProgram { printed, typed }),
            controller: None,
        })
    }

    pub fn resize(&mut self, size: Size) -> Result<(), Failure> {
        self.size = size;
        self.controller.as_ref().map_or(Ok(()), |controller| {
            controller
                .resize(console_of(size)?)
                .map_err(|cause| told_by(&cause).into())
        })
    }

    pub fn start(&mut self, start: &Invocation, at_its_end: &Waker) -> Result<Started, Failure> {
        let EndsOfTheProgram { printed, typed } = self
            .for_the_program
            .take()
            .ok_or_else(|| io::Error::from(ErrorKind::AlreadyExists))?;
        let_programs_hear_control_and_c()?;
        let (mut command, distribution) = command_of(start)?;
        let session = command
            .spawn_with(SessionOptions::new().size(console_of(self.size)?))
            .map_err(|cause| told_by(&cause))?
            .into_parts();
        let keeper = Keeper::of(session.child, at_its_end.another()?);
        let program = keeper.program.clone();
        let orders = program.orders.clone();
        let hung_up = keeper.hung_up.clone();
        let (input, output) = (session.input, session.output);
        thread::Builder::new()
            .name("console-keeper".to_owned())
            .spawn(move || keeper.keep())?;
        thread::Builder::new()
            .name("console-writer".to_owned())
            .spawn(move || write_until_the_hang_up(&typed, &hung_up, input))?;
        thread::Builder::new()
            .name("console-reader".to_owned())
            .spawn(move || {
                read_to_the_end(output, |piece| {
                    printed.send(piece).unwrap_or_else(drop);
                    true
                });
                orders
                    .send(Order::TheOutputIsOver { printed })
                    .unwrap_or_else(drop);
            })?;
        self.controller = Some(session.controller);
        Ok(Started {
            program,
            distribution,
        })
    }

    #[must_use]
    pub fn group_in_the_foreground(&self) -> Option<Group> {
        None
    }

    pub fn read(&mut self) -> Output {
        let mut piece = [0; PIECE];
        let mut bytes = Vec::new();
        let is_the_last = loop {
            let most = PIECE.min(MOST_READ_A_ROUND.saturating_sub(bytes.len()));
            if most == 0 {
                break false;
            }
            match self
                .arriving
                .receive(piece.get_mut(..most).unwrap_or_default())
            {
                Received::NothingYet => break false,
                Received::TheEnd => break true,
                Received::Bytes(count) => {
                    bytes.extend_from_slice(piece.get(..count).unwrap_or_default());
                }
            }
        };
        Output { bytes, is_the_last }
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<usize, Failure> {
        self.leaving.send(bytes)
    }
}

impl Awaited for PseudoTerminal {
    fn source(&self) -> Source {
        Source::of_both(&self.arriving, &self.leaving)
    }
}
