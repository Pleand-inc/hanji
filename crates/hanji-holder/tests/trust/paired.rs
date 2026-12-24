#![cfg(test)]

use std::collections::VecDeque;

use hanji_channel::{
    Approving, ApprovingEvent, Code, CodeOutcome, Joining, JoiningEvent, PairingEnd,
};
use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{Card, GroupId, GroupKind, Record, Signature};
use p256::ecdsa::signature::Signer;

use crate::app::App;
use crate::device::{Device, Person, approve};
use crate::world::seconds;

const ROOM_OF_THE_CODE: u16 = 4_821;

pub struct Paired {
    pub code: String,
    pub passed: Vec<Vec<u8>>,
    pub record: Record,
}

struct Pairing {
    person: Person,
    group: GroupId,
    approving: Approving,
    joining: Joining,
    to_the_approving: VecDeque<Vec<u8>>,
    to_the_joining: VecDeque<Vec<u8>>,
    record_at_the_new_device: Option<Record>,
    has_joined: bool,
    end: Option<PairingEnd>,
}

fn signed_by(key: &p256::ecdsa::SigningKey, text: &[u8]) -> Signature {
    let signature: p256::ecdsa::Signature = key.sign(text);
    Signature::from_bytes(signature.to_bytes().into())
}

fn record_of(app: &App) -> Record {
    app.record(GroupKind::Personal).unwrap()
}

impl Pairing {
    fn approves(&mut self, app: &mut App, new: &Card) -> Vec<ApprovingEvent> {
        let approval = app.states(&self.person, (self.group, approve(new)));
        assert_eq!(approval, AnswerToAnAct::Accepted);
        app.waits_for_the_record(GroupKind::Personal, |record| {
            record.card_of(new.identity()).is_some()
        });
        self.approving
            .approve(&record_of(app), self.person.id())
            .unwrap()
    }

    fn at_the_approving(&mut self, app: &mut App, events: Vec<ApprovingEvent>) {
        for event in events {
            match event {
                ApprovingEvent::Send(bytes) => self.to_the_joining.push_back(bytes),
                ApprovingEvent::CompareWithTheRecord => {
                    let events = self.approving.compare_with(&record_of(app), seconds());
                    self.at_the_approving(app, events);
                }
                ApprovingEvent::AskThePerson(asked) => {
                    let events = self.approves(app, &asked.card);
                    self.at_the_approving(app, events);
                }
                ApprovingEvent::Joined => self.has_joined = true,
                ApprovingEvent::Ended(end) => self.end = Some(end),
            }
        }
    }

    fn at_the_joining(&mut self, new: &Device, events: Vec<JoiningEvent>) {
        for event in events {
            match event {
                JoiningEvent::Send(bytes) => self.to_the_approving.push_back(bytes),
                JoiningEvent::Sign(texts) => {
                    let by_the_device_key = new.proves(&texts.for_the_device_key);
                    let by_the_approval_key =
                        signed_by(&new.person.approval, &texts.for_the_approval_key);
                    let events = self
                        .joining
                        .introduce(&by_the_device_key, &by_the_approval_key)
                        .unwrap();
                    self.at_the_joining(new, events);
                }
                JoiningEvent::AskThePerson(invitation) => {
                    self.record_at_the_new_device = Some(invitation.record);
                    let events = self.joining.joined().unwrap();
                    self.at_the_joining(new, events);
                }
                JoiningEvent::Ended(end) => self.end = Some(end),
            }
        }
    }

    fn passes_everything(&mut self, app: &mut App, new: &Device) -> Vec<Vec<u8>> {
        let mut passed = Vec::new();
        loop {
            if let Some(bytes) = self.to_the_approving.pop_front() {
                passed.push(bytes.clone());
                let events = self.approving.receive(&bytes, 0);
                self.at_the_approving(app, events);
            } else if let Some(bytes) = self.to_the_joining.pop_front() {
                passed.push(bytes.clone());
                let events = self.joining.receive(&bytes, seconds());
                self.at_the_joining(new, events);
            } else {
                return passed;
            }
        }
    }
}

pub fn pairs(app: &mut App, (person, group): (&Person, GroupId), new: &Device) -> Paired {
    let shown = Code::draw(ROOM_OF_THE_CODE).unwrap();
    let code = shown.shown().as_str().to_owned();
    let typed = Code::typed(&code).unwrap();
    let (joining, first) = Joining::begin(&typed, new.card().clone());
    let mut pairing = Pairing {
        person: person.clone(),
        group,
        approving: Approving::begin(shown, 0),
        joining,
        to_the_approving: VecDeque::from([first]),
        to_the_joining: VecDeque::new(),
        record_at_the_new_device: None,
        has_joined: false,
        end: None,
    };
    let events = pairing.approving.entered(0);
    pairing.at_the_approving(app, events);
    let passed = pairing.passes_everything(app, new);
    assert!(pairing.has_joined);
    assert_eq!(pairing.end, None);
    assert_eq!(pairing.approving.outcome(), CodeOutcome::Matched);
    Paired {
        code,
        passed,
        record: pairing.record_at_the_new_device.unwrap(),
    }
}
