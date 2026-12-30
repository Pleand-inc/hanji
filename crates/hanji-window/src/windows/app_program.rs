use std::io::{self, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::order::{OpeningOfTheWindow, Order};

use crate::missing_app::MissingApp;
use crate::orders::{Misread, order_in};
use crate::version::is_the_app_of_this_build;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MOST_BYTES_OF_ONE_READ: usize = 65_536;

#[derive(Debug)]
pub enum Came {
    Order(Order),
    Misread(Misread),
    TheEnd,
}

pub struct AppProgram {
    child: Child,
    to_the_app: Sender<Vec<u8>>,
}

pub fn look_for_the_app_of_this_build(program: &Path) -> Result<(), MissingApp> {
    let printed = Command::new(program)
        .arg("--version")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()
        .ok_or(MissingApp::HasNoFile)?;
    if is_the_app_of_this_build(&printed.stdout) {
        Ok(())
    } else {
        Err(MissingApp::IsOfAnotherBuild)
    }
}

pub fn run_without_a_window(program: &Path, word: &str) -> io::Result<ExitStatus> {
    Command::new(program)
        .arg(word)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
}

impl AppProgram {
    pub fn start(
        (program, arguments): (&Path, &[String]),
        came: Sender<Came>,
        wake: impl Fn() + Send + 'static,
    ) -> io::Result<(Self, Receiver<OpeningOfTheWindow>)> {
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        let (open, openings) = mpsc::channel();
        if let Some(from_the_app) = child.stdout.take() {
            thread::Builder::new().spawn(move || hear(from_the_app, (&came, &open), &wake))?;
        }
        let (to_the_app, messages) = mpsc::channel();
        if let Some(input) = child.stdin.take() {
            thread::Builder::new().spawn(move || say(input, &messages))?;
        }
        Ok((Self { child, to_the_app }, openings))
    }

    #[must_use]
    pub fn line(&self) -> Sender<Vec<u8>> {
        self.to_the_app.clone()
    }

    pub fn tell(&self, message: Vec<u8>) {
        self.to_the_app.send(message).unwrap_or_else(drop);
    }

    pub fn has_ended(&mut self) -> io::Result<bool> {
        self.child.try_wait().map(|status| status.is_some())
    }
}

fn say(mut input: ChildStdin, messages: &Receiver<Vec<u8>>) {
    for message in messages {
        if input.write_all(&message).is_err() {
            return;
        }
    }
}

fn hear(
    mut from_the_app: impl Read,
    (came, open): (&Sender<Came>, &Sender<OpeningOfTheWindow>),
    wake: &impl Fn(),
) {
    let mut incoming = Incoming::default();
    let mut bytes = vec![0; MOST_BYTES_OF_ONE_READ];
    loop {
        let count = from_the_app.read(&mut bytes).unwrap_or_default();
        incoming.add(bytes.get(..count).unwrap_or_default());
        let mut goes_on = count != 0;
        while let Some(next) = next_of(&mut incoming) {
            if let Came::Order(Order::OpenTheWindow(opening)) = next {
                open.send(opening).unwrap_or_else(drop);
                continue;
            }
            goes_on &= matches!(next, Came::Order(_));
            if came.send(next).is_err() || !goes_on {
                break;
            }
        }
        if !goes_on {
            came.send(Came::TheEnd).unwrap_or_else(drop);
        }
        wake();
        if !goes_on {
            return;
        }
    }
}

fn next_of(incoming: &mut Incoming) -> Option<Came> {
    let message = incoming.message().map_err(Misread::from).transpose()?;
    let order = message.and_then(|message| order_in(&message));
    Some(order.map_or_else(Came::Misread, Came::Order))
}
