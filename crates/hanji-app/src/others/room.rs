use hanji_holder::carrier::{Carrier, Cut, Happened, Place, Refusal, Room};
use hanji_holder::serving::Reach;
use nix::errno::Errno;

use crate::pipe::waiting::Interest;

const THE_OTHER_END_ENTERED: &str = "other end entered";

#[derive(Debug)]
pub enum FromTheRoom {
    IsThere,
    OtherEndEntered,
    Came(Vec<u8>),
    OtherEndLeft,
    IsGone(Cut),
}

#[derive(Debug)]
pub struct RoomLine {
    carrier: Carrier,
    unsent: Vec<Vec<u8>>,
    is_over: bool,
}

impl RoomLine {
    #[must_use]
    pub fn to(room: Room, reach: &Reach) -> Self {
        Self {
            carrier: Carrier::at_rest(reach.relay.clone(), Place::Room(room), reach.tls.clone()),
            unsent: Vec::new(),
            is_over: false,
        }
    }

    pub fn put(&mut self, frame: Vec<u8>) {
        self.unsent.push(frame);
    }

    fn send_what_waits(&mut self) {
        for frame in std::mem::take(&mut self.unsent) {
            if self.unsent.is_empty() && self.carrier.is_connected() {
                if self.carrier.send(frame.clone()).is_err() {
                    self.unsent.push(frame);
                }
            } else {
                self.unsent.push(frame);
            }
        }
    }

    pub fn connect(&mut self, now: u64) -> Vec<FromTheRoom> {
        let happened = self.carrier.connect(now);
        self.take(happened)
    }

    pub fn advance(&mut self, now: u64) -> Vec<FromTheRoom> {
        if self.is_over {
            return Vec::new();
        }
        let happened = self.carrier.turn(now);
        let told = self.take(happened);
        self.send_what_waits();
        told
    }

    fn take(&mut self, happened: Vec<Happened>) -> Vec<FromTheRoom> {
        let mut told = Vec::new();
        for happened in happened {
            match happened {
                Happened::Connected => told.push(FromTheRoom::IsThere),
                Happened::Came(frame) => told.push(FromTheRoom::Came(frame)),
                Happened::Said(words) if words == THE_OTHER_END_ENTERED => {
                    told.push(FromTheRoom::OtherEndEntered);
                }
                Happened::AttemptBegan | Happened::Said(_) => {}
                Happened::Cut { why, .. } => {
                    self.is_over = true;
                    self.carrier.disconnect();
                    told.push(if matches!(why, Cut::Refused(Refusal::OtherEndLeft)) {
                        FromTheRoom::OtherEndLeft
                    } else {
                        FromTheRoom::IsGone(why)
                    });
                }
            }
        }
        told
    }

    pub fn leave(&mut self) {
        self.send_what_waits();
        self.carrier.disconnect();
        self.is_over = true;
    }

    pub fn interests(&self) -> Result<Vec<Interest>, Errno> {
        let mut interests = Vec::new();
        if let Some(descriptor) = self.carrier.descriptor().filter(|_| !self.is_over) {
            interests.push(Interest::to_read(&descriptor)?);
            if self.carrier.waits_for_room() || !self.unsent.is_empty() {
                interests.push(Interest::to_write(&descriptor)?);
            }
        }
        Ok(interests)
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<u64> {
        self.carrier.wakes_at().filter(|_| !self.is_over)
    }
}
