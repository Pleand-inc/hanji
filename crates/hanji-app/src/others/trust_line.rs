use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hanji_holder::serving::socket_for_acts_in;
use hanji_protocol::trust::{FromApp, ToApp};
use nix::errno::Errno;

use crate::holder::wire::Wire;
use crate::pipe::waiting::Interest;

const REST_BETWEEN_TWO_TRIES: Duration = Duration::from_secs(1);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Heard {
    Reached,
    Told(ToApp),
    Lost,
}

#[derive(Debug)]
pub struct TrustLine {
    socket: PathBuf,
    wire: Option<Wire>,
    tries_at: Instant,
}

impl TrustLine {
    #[must_use]
    pub fn in_the_folder(folder: &Path, now: Instant) -> Self {
        Self {
            socket: socket_for_acts_in(folder),
            wire: None,
            tries_at: now,
        }
    }

    #[must_use]
    pub fn is_reached(&self) -> bool {
        self.wire.is_some()
    }

    pub fn send(&mut self, message: &FromApp) -> bool {
        let Some(wire) = &mut self.wire else {
            return false;
        };
        match message.to_bytes() {
            Ok(bytes) => {
                wire.put(&bytes);
                wire.move_what_can_move();
                true
            }
            Err(cause) => {
                eprintln!("hanji-app: a message on trust was not written: {cause}");
                false
            }
        }
    }

    pub fn interests(&self) -> Result<Vec<Interest>, Errno> {
        self.wire
            .as_ref()
            .map_or_else(|| Ok(Vec::new()), Wire::interests)
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        self.wire.is_none().then_some(self.tries_at)
    }

    pub fn advance(&mut self, now: Instant) -> Vec<Heard> {
        let mut heard = Vec::new();
        if self.wire.is_none() && now >= self.tries_at {
            self.tries_at = now + REST_BETWEEN_TWO_TRIES;
            self.wire = Wire::to_the_socket(&self.socket).ok();
            heard.extend(self.wire.as_ref().map(|_| Heard::Reached));
        }
        let Some(mut wire) = self.wire.take() else {
            return heard;
        };
        wire.move_what_can_move();
        loop {
            match wire.incoming.next(ToApp::read) {
                Ok(Some(told)) => heard.push(Heard::Told(told)),
                Ok(None) if wire.is_ended() => break,
                Ok(None) => {
                    self.wire = Some(wire);
                    return heard;
                }
                Err(cause) => {
                    eprintln!("hanji-app: a message on trust was not understood: {cause}");
                    break;
                }
            }
        }
        self.tries_at = now + REST_BETWEEN_TWO_TRIES;
        heard.push(Heard::Lost);
        heard
    }
}
