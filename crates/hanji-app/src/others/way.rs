use std::collections::VecDeque;

use hanji_channel::{Allowance, Envelope, FramesOnTheWay, MOST_BYTES_OF_AN_ENVELOPE, Pace};
use hanji_holder::carrier::{
    Aside, Carrier, Cut, FromTheRelay, Happened, NotSent, Place, Room, Standing,
    answer_to_a_challenge, every_statement_was_given, request_for_a_room,
};
use hanji_holder::serving::Reach;
use hanji_trust::{
    Connection, ConnectionKind, DeviceId, GroupId, Statement, packed, text_of_a_challenge,
};
use nix::errno::Errno;

use crate::others::signer::{Signed, Signer};
use crate::pipe::waiting::Interest;

const BYTES_OF_THE_KIND: usize = 2;
const NOTHING_ON_THE_WAY: FramesOnTheWay = FramesOnTheWay {
    of_the_channel: 0,
    of_every_channel: 0,
    channels: 1,
};

#[derive(Debug)]
enum Stage {
    NotConnected,
    Unproven,
    Signing(Aside<Signed>),
    HearsTheStatements,
    Member,
}

#[derive(Debug)]
pub enum Heard {
    IsAMember,
    RoomOpened(Room),
    NoRoomIsFree,
    Came(DeviceId, Vec<u8>),
    NotConnected(DeviceId),
    Cut(Cut),
}

#[derive(Debug)]
pub struct Way {
    connection: Connection,
    carrier: Carrier,
    stage: Stage,
    pace: Pace,
    unsent: VecDeque<Vec<u8>>,
}

impl Way {
    #[must_use]
    pub fn to(group: GroupId, (own, reach): (DeviceId, &Reach)) -> Self {
        let connection = Connection {
            group,
            device: own,
            kind: ConnectionKind::Viewer,
        };
        Self {
            carrier: Carrier::at_rest(
                reach.relay.clone(),
                Place::Group(connection),
                reach.tls.clone(),
            ),
            connection,
            stage: Stage::NotConnected,
            pace: Pace::of_a_new_connection(),
            unsent: VecDeque::new(),
        }
    }

    #[must_use]
    pub fn is_a_member(&self) -> bool {
        matches!(self.stage, Stage::Member)
    }

    #[must_use]
    pub fn has_unsent(&self) -> bool {
        !self.unsent.is_empty()
    }

    pub fn put(&mut self, device: DeviceId, bytes: Vec<u8>) {
        self.unsent
            .push_back(Envelope::ToAMember(device, bytes).to_bytes());
    }

    pub fn ask_for_a_room(&mut self) {
        self.unsent.push_back(request_for_a_room());
    }

    fn give(&mut self, statements: &[Statement]) {
        for pack in packed(statements, MOST_BYTES_OF_AN_ENVELOPE - BYTES_OF_THE_KIND) {
            self.unsent.push_back(Envelope::Statements(pack).to_bytes());
        }
    }

    pub fn allowance(&mut self, frames: FramesOnTheWay, now: u64) -> Option<Allowance> {
        self.pace.allowance(frames, now)
    }

    pub fn flush(&mut self, now: u64) {
        while !self.unsent.is_empty() && self.allowance(NOTHING_ON_THE_WAY, now).is_some() {
            let Some(frame) = self.unsent.pop_front() else {
                return;
            };
            match self.carrier.send(frame.clone()) {
                Ok(()) => self.pace.sent(now),
                Err(NotSent::NoRoom) => {
                    self.unsent.push_front(frame);
                    return;
                }
                Err(NotSent::NotConnected) => {
                    self.unsent.clear();
                    return;
                }
            }
        }
    }

    pub fn connect(&mut self, now: u64) -> Vec<Happened> {
        self.carrier.connect(now)
    }

    pub fn the_computer_woke(&mut self, now: u64) -> Vec<Happened> {
        self.carrier.the_computer_woke(now)
    }

    pub fn the_network_changed(&mut self, now: u64) -> Vec<Happened> {
        self.carrier.the_network_changed(now)
    }

    pub fn turn(&mut self, now: u64) -> Vec<Happened> {
        self.carrier.turn(now)
    }

    pub fn take(
        &mut self,
        happened: Vec<Happened>,
        (signer, statements): (&Signer, &[Statement]),
    ) -> Vec<Heard> {
        let mut heard = Vec::new();
        for happened in happened {
            match happened {
                Happened::AttemptBegan | Happened::Said(_) => {}
                Happened::Connected => {
                    self.stage = Stage::Unproven;
                    self.pace = Pace::of_a_new_connection();
                    self.unsent.clear();
                }
                Happened::Came(frame) if self.has_proven_itself() => {
                    heard.extend(self.hear(&frame));
                }
                Happened::Came(frame) => self.hear_before_the_proof(&frame, (signer, statements)),
                Happened::Cut { why, .. } => {
                    self.stage = Stage::NotConnected;
                    self.unsent.clear();
                    heard.push(Heard::Cut(why));
                }
            }
        }
        self.answer_what_was_signed(signer);
        heard
    }

    fn has_proven_itself(&self) -> bool {
        matches!(self.stage, Stage::HearsTheStatements | Stage::Member)
    }

    fn hear_before_the_proof(
        &mut self,
        frame: &[u8],
        (signer, statements): (&Signer, &[Statement]),
    ) {
        match FromTheRelay::read(frame) {
            Ok(FromTheRelay::Challenge(challenge)) => {
                let text = text_of_a_challenge(&challenge, &self.connection);
                match signer.sign(text) {
                    Ok(signature) => self.stage = Stage::Signing(signature),
                    Err(cause) => eprintln!("hanji-app: the signing was not started: {cause}"),
                }
            }
            Ok(FromTheRelay::BringTheStatements) => {
                self.give(statements);
                self.unsent.push_back(every_statement_was_given());
            }
            Ok(FromTheRelay::Taken) => {
                self.stage = Stage::HearsTheStatements;
                self.give(statements);
            }
            Ok(FromTheRelay::RoomOpened(_) | FromTheRelay::NoRoomIsFree) | Err(_) => {}
        }
    }

    fn hear(&mut self, frame: &[u8]) -> Option<Heard> {
        match FromTheRelay::read(frame) {
            Ok(FromTheRelay::RoomOpened(room)) => return Some(Heard::RoomOpened(room)),
            Ok(FromTheRelay::NoRoomIsFree) => return Some(Heard::NoRoomIsFree),
            Ok(
                FromTheRelay::Challenge(_) | FromTheRelay::Taken | FromTheRelay::BringTheStatements,
            )
            | Err(_) => {}
        }
        match Envelope::read(frame) {
            Ok(Envelope::Statements(content)) if content.is_empty() => {
                self.stage = Stage::Member;
                Some(Heard::IsAMember)
            }
            Ok(Envelope::FromAMember(device, content)) => Some(Heard::Came(device, content)),
            Ok(Envelope::NotConnected(device)) => Some(Heard::NotConnected(device)),
            Ok(Envelope::Statements(_) | Envelope::Ping(_) | Envelope::ToAMember(..)) | Err(_) => {
                None
            }
        }
    }

    fn answer_what_was_signed(&mut self, signer: &Signer) {
        let Stage::Signing(signature_to_come) = &self.stage else {
            return;
        };
        match signature_to_come.standing() {
            Standing::Working => {}
            Standing::Done(Ok(signature)) => {
                self.unsent
                    .push_back(answer_to_a_challenge(&signer.keys.public, &signature));
                self.stage = Stage::Unproven;
            }
            Standing::Done(Err(cause)) => {
                eprintln!("hanji-app: the challenge of the relay was not signed: {cause}");
                self.stage = Stage::Unproven;
            }
            Standing::Lost => self.stage = Stage::Unproven,
        }
    }

    pub fn end(mut self, now: u64) {
        self.flush(now);
        self.carrier.disconnect();
    }

    pub fn interests(&self) -> Result<Vec<Interest>, Errno> {
        let mut interests = Vec::new();
        if let Some(descriptor) = self.carrier.descriptor() {
            interests.push(Interest::to_read(&descriptor)?);
            if self.carrier.waits_for_room() {
                interests.push(Interest::to_write(&descriptor)?);
            }
        }
        if let Stage::Signing(signed) = &self.stage {
            interests.push(Interest::to_read(signed)?);
        }
        Ok(interests)
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<u64> {
        let sends_again_at = self.has_unsent().then(|| self.pace.allows_the_next_at());
        self.carrier
            .wakes_at()
            .into_iter()
            .chain(sends_again_at.filter(|_| !self.carrier.waits_for_room()))
            .min()
    }
}
