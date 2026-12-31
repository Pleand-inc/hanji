use std::fmt;

use hanji_channel::{Approving, ApprovingEvent, Code, CodeOutcome, Introduction, PairingEnd};
use hanji_holder::carrier::Room;
use hanji_holder::serving::WayToARelay;
use hanji_system::Interests;
use hanji_trust::{Approval, DeviceId, GroupKind, Record};

use crate::others::asked_by::AskedBy;
use crate::others::room::{FromTheRoom, RoomLine};

const MILLISECONDS_UNTIL_THE_RELAY_IS_GIVEN_UP: u64 = 10_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AddingEnd {
    RelayDidNotAnswer,
    NoRoomIsFree,
    CodeWasNotDrawn,
    RelayWasLost,
    Pairing(PairingEnd),
    Joined,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromAdding {
    Started,
    ComparesWithTheRecord,
    Ended {
        was_started: bool,
        device: Option<DeviceId>,
        end: AddingEnd,
        outcome: CodeOutcome,
    },
}

struct InTheRoom {
    line: RoomLine,
    approving: Approving,
    introduction: Option<Box<Introduction>>,
    is_approved: bool,
    was_given: bool,
}

enum Stage {
    AsksForARoom { has_asked: bool, gives_up_at: u64 },
    InTheRoom(Box<InTheRoom>),
    IsOver(AddingEnd),
}

pub struct Adding {
    pub kind: GroupKind,
    pub asked_by: AskedBy,
    stage: Stage,
    pub approves_an_administrator: bool,
}

impl fmt::Debug for Adding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let stage = match &self.stage {
            Stage::AsksForARoom { .. } => "asks for a room",
            Stage::InTheRoom(_) => "in the room",
            Stage::IsOver(_) => "is over",
        };
        formatter
            .debug_struct("Adding")
            .field("kind", &self.kind)
            .field("stage", &stage)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ShownAdding {
    WaitsForTheRelay,
    Code {
        digits: String,
        holds_until: u64,
        is_entered: bool,
    },
    AsksThePerson(Box<Introduction>),
    WaitsForTheJoining(String),
    IsOver(AddingEnd),
}

impl Adding {
    #[must_use]
    pub const fn to((kind, asked_by): (GroupKind, AskedBy), now: u64) -> Self {
        Self {
            kind,
            asked_by,
            stage: Stage::AsksForARoom {
                has_asked: false,
                gives_up_at: now.saturating_add(MILLISECONDS_UNTIL_THE_RELAY_IS_GIVEN_UP),
            },
            approves_an_administrator: false,
        }
    }

    #[must_use]
    pub fn is_over(&self) -> bool {
        matches!(self.stage, Stage::IsOver(_))
    }

    #[must_use]
    pub fn holds_until(&self) -> Option<u64> {
        match &self.stage {
            Stage::InTheRoom(room) => Some(room.approving.holds_until()),
            Stage::AsksForARoom { .. } | Stage::IsOver(_) => None,
        }
    }

    #[must_use]
    pub fn outcome(&self) -> CodeOutcome {
        match &self.stage {
            Stage::InTheRoom(room) => room.approving.outcome(),
            Stage::AsksForARoom { .. } | Stage::IsOver(_) => CodeOutcome::NobodyEntered,
        }
    }

    pub fn asks_for_its_room(&mut self) -> bool {
        match &mut self.stage {
            Stage::AsksForARoom { has_asked, .. } if !*has_asked => {
                *has_asked = true;
                true
            }
            Stage::AsksForARoom { .. } | Stage::InTheRoom(_) | Stage::IsOver(_) => false,
        }
    }

    pub fn has_to_ask_again(&mut self) {
        if let Stage::AsksForARoom { has_asked, .. } = &mut self.stage {
            *has_asked = false;
        }
    }

    #[must_use]
    pub fn shown(&self) -> ShownAdding {
        match &self.stage {
            Stage::AsksForARoom { .. } => ShownAdding::WaitsForTheRelay,
            Stage::IsOver(end) => ShownAdding::IsOver(*end),
            Stage::InTheRoom(room) => match &room.introduction {
                Some(introduction) if room.is_approved => {
                    ShownAdding::WaitsForTheJoining(introduction.shown_name.clone())
                }
                Some(introduction) => ShownAdding::AsksThePerson(introduction.clone()),
                None => ShownAdding::Code {
                    digits: room.approving.code().shown().to_string(),
                    holds_until: room.approving.holds_until(),
                    is_entered: room.approving.outcome() != CodeOutcome::NobodyEntered,
                },
            },
        }
    }

    #[must_use]
    pub fn approval(&self, now: u64) -> Option<Approval> {
        let Stage::InTheRoom(room) = &self.stage else {
            return None;
        };
        let introduction = room.introduction.as_ref()?;
        room.approving.may_be_approved(now).then(|| Approval {
            card: introduction.card.clone(),
            administrator: self.approves_an_administrator,
        })
    }

    #[must_use]
    pub fn introduced(&self) -> Option<&Introduction> {
        match &self.stage {
            Stage::InTheRoom(room) => room.introduction.as_deref(),
            Stage::AsksForARoom { .. } | Stage::IsOver(_) => None,
        }
    }

    pub fn the_room_is_open(
        &mut self,
        room: Room,
        (way, now): (&WayToARelay, u64),
    ) -> Vec<FromAdding> {
        if !matches!(self.stage, Stage::AsksForARoom { .. }) {
            return Vec::new();
        }
        let code = room
            .digits
            .parse::<u16>()
            .ok()
            .and_then(|digits| Code::draw(digits).ok());
        let Some(code) = code else {
            return self.ends(AddingEnd::CodeWasNotDrawn);
        };
        let mut line = RoomLine::to(room, way);
        let from_the_room = line.connect(now);
        self.stage = Stage::InTheRoom(Box::new(InTheRoom {
            line,
            approving: Approving::begin(code, now),
            introduction: None,
            is_approved: false,
            was_given: false,
        }));
        let mut told = vec![FromAdding::Started];
        told.extend(self.take_from_the_room(from_the_room, now));
        told
    }

    pub fn no_room_is_free(&mut self) -> Vec<FromAdding> {
        if matches!(self.stage, Stage::AsksForARoom { .. }) {
            self.ends(AddingEnd::NoRoomIsFree)
        } else {
            Vec::new()
        }
    }

    pub fn the_way_is_cut(&mut self) -> Vec<FromAdding> {
        self.has_to_ask_again();
        let Stage::InTheRoom(room) = &mut self.stage else {
            return Vec::new();
        };
        if room.is_approved {
            return Vec::new();
        }
        for event in room.approving.cancel() {
            if let ApprovingEvent::Send(bytes) = event {
                room.line.put(bytes);
            }
        }
        self.ends(AddingEnd::RelayWasLost)
    }

    pub fn the_relay_is_left(&mut self) -> Vec<FromAdding> {
        let mut told = self.the_way_is_cut();
        if !self.is_over() {
            told.extend(self.ends(AddingEnd::RelayWasLost));
        }
        told
    }

    pub fn advance(&mut self, now: u64) -> Vec<FromAdding> {
        match &mut self.stage {
            Stage::AsksForARoom { gives_up_at, .. } => {
                if now < *gives_up_at {
                    return Vec::new();
                }
                self.ends(AddingEnd::RelayDidNotAnswer)
            }
            Stage::InTheRoom(room) => {
                let from_the_room = room.line.advance(now);
                let mut told = self.take_from_the_room(from_the_room, now);
                if let Stage::InTheRoom(room) = &mut self.stage {
                    let events = room.approving.tick(now);
                    told.extend(self.take(events));
                }
                told
            }
            Stage::IsOver(_) => Vec::new(),
        }
    }

    fn take_from_the_room(&mut self, came: Vec<FromTheRoom>, now: u64) -> Vec<FromAdding> {
        let mut told = Vec::new();
        for came in came {
            let Stage::InTheRoom(room) = &mut self.stage else {
                return told;
            };
            let events = match came {
                FromTheRoom::IsThere => Vec::new(),
                FromTheRoom::OtherEndEntered => room.approving.entered(now),
                FromTheRoom::Came(bytes) => room.approving.receive(&bytes, now),
                FromTheRoom::OtherEndLeft => room.approving.left(),
                FromTheRoom::IsGone(cut) => {
                    eprintln!("hanji-app: the room of a pairing is gone: {cut}");
                    if room.approving.outcome() == CodeOutcome::NobodyEntered {
                        told.extend(self.ends(AddingEnd::RelayWasLost));
                        return told;
                    }
                    room.approving.lost_the_relay()
                }
            };
            told.extend(self.take(events));
        }
        told
    }

    fn take(&mut self, events: Vec<ApprovingEvent>) -> Vec<FromAdding> {
        let mut told = Vec::new();
        for event in events {
            let Stage::InTheRoom(room) = &mut self.stage else {
                return told;
            };
            match event {
                ApprovingEvent::Send(bytes) => room.line.put(bytes),
                ApprovingEvent::CompareWithTheRecord => {
                    told.push(FromAdding::ComparesWithTheRecord);
                }
                ApprovingEvent::AskThePerson(introduction) => {
                    room.introduction = Some(introduction);
                }
                ApprovingEvent::Joined => told.extend(self.ends(AddingEnd::Joined)),
                ApprovingEvent::Ended(end) => told.extend(self.ends(AddingEnd::Pairing(end))),
            }
        }
        told
    }

    fn ends(&mut self, end: AddingEnd) -> Vec<FromAdding> {
        let before = std::mem::replace(&mut self.stage, Stage::IsOver(end));
        let was_started = matches!(before, Stage::InTheRoom(_));
        let (device, outcome) = match before {
            Stage::InTheRoom(mut room) => {
                room.line.leave();
                (
                    room.introduction
                        .map(|introduction| introduction.card.identity()),
                    room.approving.outcome(),
                )
            }
            Stage::AsksForARoom { .. } | Stage::IsOver(_) => (None, CodeOutcome::NobodyEntered),
        };
        vec![FromAdding::Ended {
            was_started,
            device,
            end,
            outcome,
        }]
    }

    pub fn compare_with(&mut self, record: &Record, seconds: u64) -> Vec<FromAdding> {
        let Stage::InTheRoom(room) = &mut self.stage else {
            return Vec::new();
        };
        let events = room.approving.compare_with(record, seconds);
        self.take(events)
    }

    pub fn was_approved(&mut self) {
        if let Stage::InTheRoom(room) = &mut self.stage {
            room.is_approved = true;
        }
    }

    pub fn give_the_record(&mut self, (record, own): (&Record, DeviceId)) -> Vec<FromAdding> {
        let Stage::InTheRoom(room) = &mut self.stage else {
            return Vec::new();
        };
        let has_the_card = room
            .introduction
            .as_ref()
            .is_some_and(|introduction| record.card_of(introduction.card.identity()).is_some());
        if !room.is_approved || room.was_given || !has_the_card {
            return Vec::new();
        }
        room.was_given = true;
        match room.approving.approve(record, own) {
            Ok(events) => self.take(events),
            Err(cause) => {
                eprintln!("hanji-app: the record was not given to the new device: {cause}");
                self.ends(AddingEnd::Pairing(PairingEnd::PairingBroken))
            }
        }
    }

    pub fn refuse(&mut self) -> Vec<FromAdding> {
        match &mut self.stage {
            Stage::InTheRoom(room) => {
                let events = if room.introduction.is_some() {
                    room.approving.refuse()
                } else {
                    room.approving.cancel()
                };
                self.take(events)
            }
            Stage::AsksForARoom { .. } => self.ends(AddingEnd::Pairing(PairingEnd::Cancelled)),
            Stage::IsOver(_) => Vec::new(),
        }
    }

    pub fn interests(&self) -> Interests {
        match &self.stage {
            Stage::InTheRoom(room) => room.line.interests(),
            Stage::AsksForARoom { .. } | Stage::IsOver(_) => Interests::default(),
        }
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<u64> {
        match &self.stage {
            Stage::AsksForARoom { gives_up_at, .. } => Some(*gives_up_at),
            Stage::InTheRoom(room) => room
                .line
                .wakes_at()
                .into_iter()
                .chain((!room.is_approved).then(|| room.approving.holds_until()))
                .min(),
            Stage::IsOver(_) => None,
        }
    }
}
