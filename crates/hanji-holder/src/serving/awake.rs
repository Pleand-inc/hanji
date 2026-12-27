use std::io;
use std::path::PathBuf;
use std::process::{self, Child, Command, Stdio};

use rustix::process::{Pid, Signal, kill_process};

use super::connection::Origin;
use super::engine::Engine;
use super::holder::Holder;
use crate::log::Event;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    ADeviceIsAttached,
    ItIsOpenToOtherDevices,
}

impl Want {
    const fn word(self) -> &'static str {
        match self {
            Self::ADeviceIsAttached => "-i",
            Self::ItIsOpenToOtherDevices => "-s",
        }
    }
}

#[derive(Debug)]
struct Keeper {
    want: Want,
    child: Child,
}

#[derive(Debug)]
pub struct Awake {
    program: PathBuf,
    not_started: Vec<Want>,
    keepers: Vec<Keeper>,
    leaving: Vec<Child>,
}

impl Awake {
    pub fn kept_by(program: PathBuf) -> Self {
        Self {
            program,
            not_started: Vec::new(),
            keepers: Vec::new(),
            leaving: Vec::new(),
        }
    }

    pub fn is_kept(&mut self, want: Want, holds: bool) -> io::Result<()> {
        if !holds {
            self.not_started.retain(|other| *other != want);
            self.let_go(want);
            return Ok(());
        }
        if self.is_wanted_for(want) {
            return Ok(());
        }
        match self.start(want) {
            Ok(child) => {
                self.keepers.push(Keeper { want, child });
                Ok(())
            }
            Err(cause) => {
                self.not_started.push(want);
                Err(cause)
            }
        }
    }

    pub fn is_wanted_for(&self, want: Want) -> bool {
        self.not_started.contains(&want) || self.keepers.iter().any(|keeper| keeper.want == want)
    }

    pub fn has_no_child(&self) -> bool {
        self.keepers.is_empty() && self.leaving.is_empty()
    }

    fn start(&self, want: Want) -> io::Result<Child> {
        Command::new(&self.program)
            .args([want.word(), "-w", &process::id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }

    fn let_go(&mut self, want: Want) {
        for keeper in self.keepers.extract_if(.., |keeper| keeper.want == want) {
            kill_process(Pid::from_child(&keeper.child), Signal::TERM).unwrap_or_else(drop);
            self.leaving.push(keeper.child);
        }
    }

    pub fn let_everything_go(&mut self) {
        self.let_go(Want::ADeviceIsAttached);
        self.let_go(Want::ItIsOpenToOtherDevices);
        self.not_started.clear();
    }

    pub fn children_changed(&mut self) {
        let still_runs = |child: &mut Child| child.try_wait().is_ok_and(|status| status.is_none());
        self.leaving.retain_mut(still_runs);
        self.not_started.extend(
            self.keepers
                .extract_if(.., |keeper| !still_runs(&mut keeper.child))
                .map(|keeper| keeper.want),
        );
    }
}

impl<E: Engine> Holder<E> {
    pub fn is_open_to_other_devices(&mut self, is_open: bool) {
        self.keeps_awake(Want::ItIsOpenToOtherDevices, is_open);
    }

    pub(super) fn keeps_awake(&mut self, want: Want, holds: bool) {
        if let Err(cause) = self.awake.is_kept(want, holds) {
            self.log.write(Event::CaffeinateNotStarted {
                error: (&cause).into(),
            });
        }
    }

    pub(super) fn another_device_may_be_attached(&mut self) {
        let is_attached = self.connections.values().any(|connection| {
            connection.is_attached() && connection.origin == Origin::AnotherDevice
        });
        self.keeps_awake(Want::ADeviceIsAttached, is_attached);
    }

    pub(super) fn what_keeps_awake_changed(&mut self) {
        self.awake.children_changed();
    }

    pub(super) fn let_the_computer_sleep(&mut self) {
        self.awake.let_everything_go();
    }
}
