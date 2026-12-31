use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hanji_protocol::command::{DeviceCommand, MOST_BYTES_OF_A_COMMAND};
use hanji_system::{Caller, Failure, Interests, Listener, User};

use crate::holder::wire::Wire;

const PLACE: &str = if cfg!(windows) {
    "app.pipe"
} else {
    "app.sock"
};
const LONGEST_WAIT_FOR_A_COMMAND: Duration = Duration::from_secs(5);
const LONGEST_FAREWELL: Duration = Duration::from_secs(5);
const REST_AFTER_A_FAILURE: Duration = Duration::from_secs(1);
const MOST_VISITORS: usize = 16;

#[must_use]
pub fn place_for_commands_in(folder: &Path) -> PathBuf {
    folder.join(PLACE)
}

#[must_use]
pub fn has_left(caller: &mut Wire) -> bool {
    caller.move_until_more_came_than(0);
    caller.is_ended() || caller.incoming.count() > 0
}

#[derive(Debug)]
struct Visitor {
    wire: Wire,
    leaves_at: Instant,
}

enum Said {
    Nothing,
    Command(DeviceCommand),
    SomethingElse,
}

impl Visitor {
    fn said(&mut self) -> Said {
        self.wire.move_until_more_came_than(MOST_BYTES_OF_A_COMMAND);
        if self.wire.incoming.count() > MOST_BYTES_OF_A_COMMAND {
            return Said::SomethingElse;
        }
        match self.wire.incoming.next(DeviceCommand::read) {
            Ok(Some(command)) if self.wire.incoming.count() == 0 => Said::Command(command),
            Ok(None) if !self.wire.is_ended() => Said::Nothing,
            Ok(Some(_) | None) | Err(_) => Said::SomethingElse,
        }
    }
}

#[derive(Debug)]
pub struct Door {
    place: PathBuf,
    listener: Option<Listener>,
    rests_until: Option<Instant>,
    visitors: Vec<Visitor>,
    leaving: Vec<Visitor>,
}

impl Door {
    #[must_use]
    pub fn in_the_folder(folder: &Path) -> Self {
        Self {
            place: place_for_commands_in(folder),
            listener: None,
            rests_until: None,
            visitors: Vec::new(),
            leaving: Vec::new(),
        }
    }

    pub fn open(&mut self) {
        if self.listener.is_none() {
            self.listener = Listener::takes_the_place(&self.place)
                .and_then(|()| Listener::open(self.place.clone(), User::of_this_program()))
                .inspect_err(|cause| eprintln!("hanji-app: no command can come in: {cause}"))
                .ok();
        }
    }

    fn open_listener(&self) -> Option<&Listener> {
        self.listener
            .as_ref()
            .filter(|_| self.rests_until.is_none() && self.visitors.len() < MOST_VISITORS)
    }

    fn next_visitor(&self) -> Result<Option<Wire>, Failure> {
        while let Some(listener) = self.open_listener() {
            match listener.next_caller()? {
                Caller::LetIn(endpoint) => return Ok(Some(Wire::over(endpoint))),
                Caller::TurnedAway => {}
                Caller::Nobody => return Ok(None),
            }
        }
        Ok(None)
    }

    fn let_in(&mut self, now: Instant) {
        self.rests_until.take_if(|until| now >= *until);
        loop {
            match self.next_visitor() {
                Ok(Some(wire)) => self.visitors.push(Visitor {
                    wire,
                    leaves_at: now + LONGEST_WAIT_FOR_A_COMMAND,
                }),
                Ok(None) => return,
                Err(cause) => {
                    eprintln!("hanji-app: a command was not let in: {cause}");
                    self.rests_until = Some(now + REST_AFTER_A_FAILURE);
                }
            }
        }
    }

    pub fn advance(&mut self, now: Instant) -> Vec<(DeviceCommand, Wire)> {
        self.leaving
            .retain_mut(|visitor| now < visitor.leaves_at && !has_left(&mut visitor.wire));
        self.let_in(now);
        let mut commands = Vec::new();
        for mut visitor in std::mem::take(&mut self.visitors) {
            match visitor.said() {
                Said::Nothing if now < visitor.leaves_at => self.visitors.push(visitor),
                Said::Command(command) => commands.push((command, visitor.wire)),
                Said::Nothing | Said::SomethingElse => {}
            }
        }
        commands
    }

    pub fn see_off(&mut self, wire: Wire, now: Instant) {
        self.leaving.push(Visitor {
            wire,
            leaves_at: now + LONGEST_FAREWELL,
        });
    }

    pub fn interests(&self) -> Interests {
        let mut interests = Interests::default();
        if let Some(listener) = self.open_listener() {
            interests.wait_to_read(listener);
        }
        for visitor in self.visitors.iter().chain(&self.leaving) {
            interests.extend(visitor.wire.interests());
        }
        interests
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        let visitors = self.visitors.iter().chain(&self.leaving);
        visitors
            .map(|visitor| visitor.leaves_at)
            .chain(self.rests_until)
            .min()
    }
}
