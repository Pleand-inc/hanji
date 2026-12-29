#![cfg(test)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Instant;

use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::relay::RelayHost;
use hanji_protocol::trust::{
    AnswerToAnAct, AnswerToSettingUp, DeviceIdentity, FromApp, GroupKind as Kind, LogOfAccess,
    OpenRemoval, OwnKeys, SetUp, StandingOfARelay, ToApp, TrustOnDisk,
};
use hanji_trust::{Act, ActNumber, Body, Card, GroupId, GroupKind, Keys, Record, Widening};

use crate::device::{GROUP_OF_A_FOUNDING, Person};
use crate::enclave_of_a_test::approval_key_of;
use crate::world::{PATIENCE, seconds};

pub const NAME_OF_THE_COMPUTER: &str = "회사 맥";

#[derive(Default)]
pub struct Told {
    pub numbers: Vec<ActNumber>,
    pub answers: Vec<AnswerToAnAct>,
    pub set_up: Vec<AnswerToSettingUp>,
    pub keys: Option<OwnKeys>,
    pub records: BTreeMap<bool, Vec<u8>>,
    pub let_in: Option<Vec<DeviceIdentity>>,
    pub is_open: Option<bool>,
    pub attached: Option<Vec<DeviceIdentity>>,
    pub removals: Option<Vec<OpenRemoval>>,
    pub trust_on_disk: Option<TrustOnDisk>,
    pub relays: BTreeMap<bool, StandingOfARelay>,
    pub log_of_access: Option<LogOfAccess>,
}

pub struct App {
    stream: UnixStream,
    came: Vec<u8>,
    is_closed: bool,
    parts: Vec<u8>,
    parts_of_the_removals: Vec<OpenRemoval>,
    pub told: Told,
}

fn is_personal(kind: Kind) -> bool {
    kind == Kind::Personal
}

impl App {
    pub fn over(stream: UnixStream) -> Self {
        stream.set_read_timeout(Some(PATIENCE)).unwrap();
        Self {
            stream,
            came: Vec::new(),
            is_closed: false,
            parts: Vec::new(),
            parts_of_the_removals: Vec::new(),
            told: Told::default(),
        }
    }

    pub fn sends(&mut self, message: &FromApp) {
        self.stream.write_all(&message.to_bytes().unwrap()).unwrap();
    }

    pub fn names_the_relay(&mut self, name: &str) {
        let host = RelayHost::named_by(name);
        assert!(host.is_some(), "{name}");
        self.sends(&FromApp::Relay(host));
    }

    pub fn names_no_relay(&mut self) {
        self.sends(&FromApp::Relay(None));
    }

    pub fn is_answered(&mut self) {
        self.number();
    }

    fn take(&mut self, message: ToApp) {
        match message {
            ToApp::NumberForAnAct(number) => {
                self.told.numbers.push(ActNumber::from_bytes(number.0));
            }
            ToApp::AnswerToAnAct(answer) => self.told.answers.push(answer),
            ToApp::AnswerToSettingUp(answer) => self.told.set_up.push(answer),
            ToApp::OwnKeys(keys) => self.told.keys = Some(keys),
            ToApp::RecordOfAGroup(record) => {
                self.parts.extend(record.part);
                if !record.more_follows {
                    let whole = std::mem::take(&mut self.parts);
                    self.told.records.insert(is_personal(record.group), whole);
                }
            }
            ToApp::LetIn(devices) => self.told.let_in = Some(devices),
            ToApp::IsOpenToOthers(is_open) => self.told.is_open = Some(is_open),
            ToApp::Attached(devices) => self.told.attached = Some(devices),
            ToApp::OpenRemovals(part) => {
                self.parts_of_the_removals.extend(part.removals);
                if !part.more_follows {
                    self.told.removals = Some(std::mem::take(&mut self.parts_of_the_removals));
                }
            }
            ToApp::TrustOnDisk(standing) => self.told.trust_on_disk = Some(standing),
            ToApp::LogOfAccess(log) => self.told.log_of_access = Some(log),
            ToApp::RelayOfAGroup(relay) => {
                self.told
                    .relays
                    .insert(is_personal(relay.group), relay.standing);
            }
        }
    }

    fn hear(&mut self) {
        let mut bytes = vec![0; 65_536];
        let count = self.stream.read(&mut bytes).unwrap();
        self.is_closed = count == 0;
        self.came.extend(&bytes[..count]);
        while let Some((message, rest)) = message_at_the_start(&self.came).unwrap() {
            let (message, rest) = (ToApp::read(message).unwrap(), rest.to_vec());
            self.came = rest;
            self.take(message);
        }
    }

    pub fn waits_for(&mut self, what: &str, is_so: impl Fn(&Told) -> bool) {
        let began = Instant::now();
        while !is_so(&self.told) {
            assert!(!self.is_closed, "closed in place of {what}");
            assert!(began.elapsed() < PATIENCE, "waited for {what}");
            self.hear();
        }
    }

    pub fn number(&mut self) -> ActNumber {
        let before = self.told.numbers.len();
        self.sends(&FromApp::RequestForANumber);
        self.waits_for("a number", |told| told.numbers.len() > before);
        self.told.numbers[before]
    }

    pub fn does(&mut self, act: &Act) -> AnswerToAnAct {
        let before = self.told.answers.len();
        self.sends(&FromApp::Act(act.to_bytes()));
        self.waits_for("an answer to an act", |told| told.answers.len() > before);
        self.told.answers[before]
    }

    pub fn widens(&mut self, person: &Person, widening: Widening) -> AnswerToAnAct {
        let number = self.number();
        self.does(&person.widens(widening, number))
    }

    pub fn states(&mut self, person: &Person, (group, body): (GroupId, Body)) -> AnswerToAnAct {
        let number = self.number();
        let statement = person.states((group, body), (seconds(), number));
        self.does(&Act::State(Box::new(statement)))
    }

    pub fn asks_to_set_up(&mut self, gives_up_its_groups: bool) -> AnswerToSettingUp {
        let before = self.told.set_up.len();
        self.sends(&FromApp::SetUp(SetUp {
            gives_up_its_groups,
        }));
        self.waits_for("an answer to the setting up", |told| {
            told.set_up.len() > before
        });
        self.told.set_up[before]
    }

    pub fn person_of_the_computer(&mut self) -> Person {
        self.waits_for("the own keys", |told| {
            matches!(told.keys, Some(OwnKeys::Made(_)))
        });
        let Some(OwnKeys::Made(bytes)) = &self.told.keys else {
            panic!("no keys were told");
        };
        let (keys, _) = Keys::at_the_start(bytes).unwrap();
        Person {
            card: Card::new(keys, NAME_OF_THE_COMPUTER.to_owned()).unwrap(),
            approval: approval_key_of(&keys),
        }
    }

    pub fn sets_up(&mut self) -> Person {
        assert_eq!(self.asks_to_set_up(false), AnswerToSettingUp::Done);
        self.person_of_the_computer()
    }

    pub fn record(&self, kind: GroupKind) -> Option<Record> {
        let is_personal = kind == GroupKind::Personal;
        self.told
            .records
            .get(&is_personal)
            .filter(|record| !record.is_empty())
            .map(|record| Record::read(record).unwrap())
    }

    pub fn waits_for_the_record(&mut self, kind: GroupKind, is_so: impl Fn(&Record) -> bool) {
        let began = Instant::now();
        while !self.record(kind).is_some_and(|record| is_so(&record)) {
            assert!(began.elapsed() < PATIENCE, "waited for a record");
            self.hear();
        }
    }

    pub fn founds(&mut self, person: &Person, kind: GroupKind) -> GroupId {
        let founding = (GROUP_OF_A_FOUNDING, person.founding(kind));
        assert_eq!(self.states(person, founding), AnswerToAnAct::Accepted);
        self.waits_for_the_record(kind, |_| true);
        self.record(kind).unwrap().group()
    }

    pub fn turns_it_on(&mut self, person: &Person) {
        assert_eq!(
            self.widens(person, Widening::TurnOn),
            AnswerToAnAct::Accepted
        );
    }
}
