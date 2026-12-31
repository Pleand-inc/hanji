use std::fmt;

use hanji_channel::{Code, Invitation, Joining, JoiningEvent, PairingEnd};
use hanji_holder::carrier::{Cut, Room};
use hanji_holder::serving::WayToARelay;
use hanji_system::{Aside, Interests, Standing};
use hanji_trust::{Card, DeviceId};

use crate::others::asked_by::AskedBy;
use crate::others::room::{FromTheRoom, RoomLine};
use crate::others::signer::{Signed, Signer};
use crate::others::why_not::WhyNot;

const MILLISECONDS_UNTIL_THE_RELAY_IS_GIVEN_UP: u64 = 10_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JoiningEnd {
    NotReached(WhyNot),
    KeysWereNotShown,
    Pairing(PairingEnd),
    Joined,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromJoining {
    Started,
    Ended {
        was_started: bool,
        device: Option<DeviceId>,
        end: JoiningEnd,
    },
}

enum Proof {
    NotDue,
    Due(Vec<u8>),
    BeingSigned(Aside<Signed>),
}

enum Stage {
    Connects {
        code: Code,
        card: Box<Card>,
        gives_up_at: u64,
    },
    Runs(Box<Joining>, Proof),
    IsOver(JoiningEnd),
}

pub struct Entering {
    pub asked_by: AskedBy,
    line: RoomLine,
    stage: Stage,
    invitation: Option<Box<Invitation>>,
}

impl fmt::Debug for Entering {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let stage = match &self.stage {
            Stage::Connects { .. } => "connects",
            Stage::Runs(..) => "runs",
            Stage::IsOver(_) => "is over",
        };
        formatter
            .debug_struct("Entering")
            .field("stage", &stage)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug)]
pub enum ShownJoining {
    IsAtWork,
    AsksThePerson(Box<Invitation>),
    IsOver(JoiningEnd),
}

impl Entering {
    #[must_use]
    pub fn with(
        (code, card): (Code, Card),
        (way, now): (&WayToARelay, u64),
        asked_by: AskedBy,
    ) -> Self {
        let room = Room {
            digits: code.room().to_owned(),
            ticket: None,
        };
        let mut line = RoomLine::to(room, way);
        drop(line.connect(now));
        Self {
            asked_by,
            line,
            stage: Stage::Connects {
                code,
                card: Box::new(card),
                gives_up_at: now.saturating_add(MILLISECONDS_UNTIL_THE_RELAY_IS_GIVEN_UP),
            },
            invitation: None,
        }
    }

    #[must_use]
    pub const fn is_over(&self) -> bool {
        matches!(self.stage, Stage::IsOver(_))
    }

    #[must_use]
    pub fn shown(&self) -> ShownJoining {
        match (&self.stage, &self.invitation) {
            (Stage::IsOver(end), _) => ShownJoining::IsOver(*end),
            (Stage::Connects { .. } | Stage::Runs(..), Some(invitation)) => {
                ShownJoining::AsksThePerson(invitation.clone())
            }
            (Stage::Connects { .. } | Stage::Runs(..), None) => ShownJoining::IsAtWork,
        }
    }

    #[must_use]
    pub fn invitation(&self) -> Option<&Invitation> {
        self.invitation.as_deref()
    }

    pub fn advance(&mut self, signer: &Signer, (now, seconds): (u64, u64)) -> Vec<FromJoining> {
        let mut told = Vec::new();
        for came in self.line.advance(now) {
            told.extend(self.take_what_came(came, seconds));
        }
        if let Stage::Connects { gives_up_at, .. } = &self.stage
            && now >= *gives_up_at
        {
            told.extend(self.ends(JoiningEnd::NotReached(WhyNot::RelayNotReached)));
        }
        told.extend(self.show_the_keys(signer));
        told
    }

    fn take_what_came(&mut self, came: FromTheRoom, seconds: u64) -> Vec<FromJoining> {
        match (&mut self.stage, came) {
            (Stage::Connects { .. }, FromTheRoom::IsThere) => self.begins(),
            (Stage::Connects { .. }, FromTheRoom::IsGone(cut)) => self.was_not_let_in(&cut),
            (Stage::Runs(joining, _), FromTheRoom::Came(bytes)) => {
                let events = joining.receive(&bytes, seconds);
                self.take(events)
            }
            (Stage::Runs(joining, _), FromTheRoom::OtherEndLeft) => {
                let events = joining.left();
                self.take(events)
            }
            (Stage::Runs(joining, _), FromTheRoom::IsGone(cut)) => {
                eprintln!("hanji-app: the room of a pairing is gone: {cut}");
                let events = joining.lost_the_relay();
                self.take(events)
            }
            (Stage::Connects { .. }, FromTheRoom::OtherEndLeft) => {
                self.ends(JoiningEnd::Pairing(PairingEnd::OtherEndLeft))
            }
            (Stage::Connects { .. }, FromTheRoom::Came(_) | FromTheRoom::OtherEndEntered)
            | (Stage::Runs(..), FromTheRoom::IsThere | FromTheRoom::OtherEndEntered)
            | (Stage::IsOver(_), _) => Vec::new(),
        }
    }

    fn begins(&mut self) -> Vec<FromJoining> {
        let Stage::Connects { code, card, .. } = &self.stage else {
            return Vec::new();
        };
        let (joining, message) = Joining::begin(code, (**card).clone());
        self.line.put(message);
        self.stage = Stage::Runs(Box::new(joining), Proof::NotDue);
        vec![FromJoining::Started]
    }

    pub fn the_relay_is_left(&mut self) -> Vec<FromJoining> {
        self.ends(match self.stage {
            Stage::Connects { .. } => JoiningEnd::NotReached(WhyNot::RelayNotReached),
            Stage::Runs(..) | Stage::IsOver(_) => JoiningEnd::Pairing(PairingEnd::PairingBroken),
        })
    }

    fn was_not_let_in(&mut self, cut: &Cut) -> Vec<FromJoining> {
        self.ends(JoiningEnd::NotReached(WhyNot::of_a_cut_of_the_relay(cut)))
    }

    fn take(&mut self, events: Vec<JoiningEvent>) -> Vec<FromJoining> {
        let mut told = Vec::new();
        for event in events {
            match event {
                JoiningEvent::Send(bytes) => self.line.put(bytes),
                JoiningEvent::SignWithTheDeviceKey(text) => {
                    if let Stage::Runs(_, proof) = &mut self.stage {
                        *proof = Proof::Due(text);
                    }
                }
                JoiningEvent::AskThePerson(invitation) => self.invitation = Some(invitation),
                JoiningEvent::Ended(end) => told.extend(self.ends(JoiningEnd::Pairing(end))),
            }
        }
        told
    }

    fn ends(&mut self, end: JoiningEnd) -> Vec<FromJoining> {
        if self.is_over() {
            return Vec::new();
        }
        let was_started = matches!(self.stage, Stage::Runs(..));
        self.stage = Stage::IsOver(end);
        self.line.leave();
        let device = self
            .invitation
            .take()
            .map(|invitation| invitation.approving);
        vec![FromJoining::Ended {
            was_started,
            device,
            end,
        }]
    }

    fn show_the_keys(&mut self, signer: &Signer) -> Vec<FromJoining> {
        let Stage::Runs(joining, proof) = &mut self.stage else {
            return Vec::new();
        };
        match std::mem::replace(proof, Proof::NotDue) {
            Proof::NotDue => Vec::new(),
            Proof::Due(text) => match signer.sign(text) {
                Ok(signature) => {
                    *proof = Proof::BeingSigned(signature);
                    Vec::new()
                }
                Err(cause) => {
                    eprintln!("hanji-app: the signing was not started: {cause}");
                    self.gives_up()
                }
            },
            Proof::BeingSigned(signature) => match signature.standing() {
                Standing::Working => {
                    *proof = Proof::BeingSigned(signature);
                    Vec::new()
                }
                Standing::Done(Ok(signature)) => match joining.introduce(&signature) {
                    Ok(events) => self.take(events),
                    Err(cause) => {
                        eprintln!("hanji-app: the keys were not shown: {cause}");
                        self.gives_up()
                    }
                },
                Standing::Done(Err(cause)) => {
                    eprintln!("hanji-app: the keys were not shown: {cause}");
                    self.gives_up()
                }
                Standing::Lost => self.gives_up(),
            },
        }
    }

    fn gives_up(&mut self) -> Vec<FromJoining> {
        if let Stage::Runs(joining, _) = &mut self.stage {
            for event in joining.cancel() {
                if let JoiningEvent::Send(bytes) = event {
                    self.line.put(bytes);
                }
            }
        }
        self.ends(JoiningEnd::KeysWereNotShown)
    }

    pub fn cancel(&mut self) -> Vec<FromJoining> {
        match &mut self.stage {
            Stage::Runs(joining, _) => {
                let events = joining.cancel();
                self.take(events)
            }
            Stage::Connects { .. } => self.ends(JoiningEnd::Pairing(PairingEnd::Cancelled)),
            Stage::IsOver(_) => Vec::new(),
        }
    }

    pub fn was_joined(&mut self) -> Vec<FromJoining> {
        if let Stage::Runs(joining, _) = &mut self.stage {
            match joining.joined() {
                Ok(events) => drop(self.take(events)),
                Err(cause) => eprintln!("hanji-app: the joining was not told: {cause}"),
            }
        }
        self.ends(JoiningEnd::Joined)
    }

    pub fn interests(&self) -> Interests {
        let mut interests = self.line.interests();
        if let Stage::Runs(_, Proof::BeingSigned(signature)) = &self.stage {
            interests.wait_to_read(signature);
        }
        interests
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<u64> {
        let of_the_stage = match &self.stage {
            Stage::Connects { gives_up_at, .. } => Some(*gives_up_at),
            Stage::Runs(_, Proof::Due(_)) => Some(0),
            Stage::Runs(_, Proof::NotDue | Proof::BeingSigned(_)) | Stage::IsOver(_) => None,
        };
        self.line.wakes_at().into_iter().chain(of_the_stage).min()
    }
}
