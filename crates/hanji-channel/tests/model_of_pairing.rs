#![cfg(test)]

use std::collections::VecDeque;

use hanji_channel::{Approving, ApprovingEvent, Code, Joining, JoiningEvent};
use hanji_trust::{
    ActNumber, Approval, Body, Card, ChannelKey, DeviceId, Draft, Founding, GroupId, GroupKind,
    Keys, Record, Signature, SigningKey, Statement,
};
use p256::ecdsa::signature::Signer;
use serde::Deserialize;
use serde::de::IgnoredAny;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const START: u64 = 1_800_000_000;
const LATER: u64 = START + 1_000;
const HALF_OF_THE_TIME: u64 = 150_000;
const HANDSHAKE_OF_NOBODY: [u8; 4] = [2, 9, 9, 9];
const SEALED_BY_NOBODY: [u8; 4] = [3, 9, 9, 9];
const CHANGED_ON_THE_WAY: [u8; 1] = [99];

const PAIRING: Model = Model {
    file: "pairing.qnt",
    replay,
};

#[derive(Deserialize)]
struct Set<Item> {
    #[serde(rename = "#set")]
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct ModelApproving {
    step: String,
    entry: Number,
    approved: Set<String>,
}

#[derive(Deserialize)]
struct ModelJoining {
    step: String,
    code: Number,
    group: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelLine {
    to_the_approving: Vec<IgnoredAny>,
    to_the_new: Vec<IgnoredAny>,
}

#[derive(Deserialize)]
struct World {
    approving: ModelApproving,
    joining: ModelJoining,
    line: ModelLine,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Act {
    #[serde(rename = "act")]
    name: String,
    kind: String,
    is_to_the_new: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct End {
    goes_on: bool,
    asks_the_person: bool,
    messages_to_it: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Shown {
    approving: End,
    joining: End,
    is_the_new_device_approved: bool,
    has_the_new_device_joined: bool,
}

struct SecretKeys {
    device: p256::ecdsa::SigningKey,
    approval: p256::ecdsa::SigningKey,
}

struct Device {
    card: Card,
    keys: SecretKeys,
}

struct Replayed {
    member: Device,
    new: Device,
    record: Record,
    now: u64,
    codes: Vec<String>,
    approving: Option<Approving>,
    joining: Option<Joining>,
    to_the_approving: VecDeque<Vec<u8>>,
    to_the_new: VecDeque<Vec<u8>>,
    introduced: Option<Card>,
    is_invited: bool,
    has_joined: bool,
}

fn secret(number: u8, which: u8) -> p256::ecdsa::SigningKey {
    let mut scalar = [0; 32];
    scalar[30] = which;
    scalar[31] = number;
    p256::ecdsa::SigningKey::from_slice(&scalar).unwrap()
}

fn public_part(key: &p256::ecdsa::SigningKey) -> SigningKey {
    let point = key.verifying_key().to_sec1_point(false);
    SigningKey::from_bytes(point.as_bytes().try_into().unwrap()).unwrap()
}

fn sign(key: &p256::ecdsa::SigningKey, text: &[u8]) -> Signature {
    let signature: p256::ecdsa::Signature = key.sign(text);
    Signature::from_bytes(signature.to_bytes().into())
}

fn another_code_than(code: &Code) -> Code {
    let room = code.room().parse().unwrap();
    loop {
        let other = Code::draw(room).unwrap();
        if other.shown() != code.shown() {
            return other;
        }
    }
}

impl Device {
    fn new(number: u8, name: &str) -> Self {
        let (device, approval) = (secret(number, 1), secret(number, 2));
        let channel = ChannelKey::from_bytes([number; 32]);
        let keys = Keys::new(public_part(&device), public_part(&approval), channel).unwrap();
        Self {
            card: Card::new(keys, name.to_owned()).unwrap(),
            keys: SecretKeys { device, approval },
        }
    }

    fn id(&self) -> DeviceId {
        self.card.identity()
    }

    fn states(&self, group: GroupId, body: Body) -> Statement {
        let draft = Draft {
            group,
            signer: self.id(),
            signed_at: START,
            number: ActNumber::from_bytes([1; 16]),
            body,
        };
        let signature = sign(&self.keys.approval, &draft.text().unwrap());
        draft.signed_with(&signature).unwrap()
    }

    fn founds_a_personal_group(&self) -> Record {
        let founding = Founding {
            kind: GroupKind::Personal,
            name: String::new(),
            founder: self.card.clone(),
        };
        let none = GroupId::from_bytes([0; 32]);
        Record::founded_by(self.states(none, Body::Found(founding))).unwrap()
    }
}

impl Replayed {
    fn new() -> Self {
        let member = Device::new(1, "맥 미니");
        Self {
            record: member.founds_a_personal_group(),
            member,
            new: Device::new(2, "집 맥북"),
            now: 0,
            codes: Vec::new(),
            approving: None,
            joining: None,
            to_the_approving: VecDeque::new(),
            to_the_new: VecDeque::new(),
            introduced: None,
            is_invited: false,
            has_joined: false,
        }
    }

    fn code_numbered(&self, number: Number) -> Code {
        let index = usize::try_from(number.0 - 1).unwrap();
        Code::typed(&self.codes[index]).unwrap()
    }

    fn note_at_the_approving(&mut self, events: Vec<ApprovingEvent>) {
        for event in events {
            match event {
                ApprovingEvent::Send(bytes) => self.to_the_new.push_back(bytes),
                ApprovingEvent::CompareWithTheRecord => {
                    let events = self
                        .approving
                        .as_mut()
                        .unwrap()
                        .compare_with(&self.record, LATER);
                    self.note_at_the_approving(events);
                }
                ApprovingEvent::AskThePerson(asked) => self.introduced = Some(asked.card),
                ApprovingEvent::Joined | ApprovingEvent::Ended(_) => {}
            }
        }
    }

    fn note_at_the_new(&mut self, events: Vec<JoiningEvent>) {
        for event in events {
            match event {
                JoiningEvent::Send(bytes) => self.to_the_approving.push_back(bytes),
                JoiningEvent::Sign(texts) => {
                    let by_the_device_key = sign(&self.new.keys.device, &texts.for_the_device_key);
                    let by_the_approval_key =
                        sign(&self.new.keys.approval, &texts.for_the_approval_key);
                    let events = self
                        .joining
                        .as_mut()
                        .unwrap()
                        .introduce(&by_the_device_key, &by_the_approval_key)
                        .unwrap();
                    self.note_at_the_new(events);
                }
                JoiningEvent::AskThePerson(_) => self.is_invited = true,
                JoiningEvent::Ended(_) => {}
            }
        }
    }

    fn at_the_approving(&mut self, does: impl FnOnce(&mut Approving, u64) -> Vec<ApprovingEvent>) {
        if let Some(approving) = &mut self.approving {
            let events = does(approving, self.now);
            self.note_at_the_approving(events);
        }
    }

    fn at_the_new(&mut self, does: impl FnOnce(&mut Joining) -> Vec<JoiningEvent>) {
        if let Some(joining) = &mut self.joining {
            let events = does(joining);
            self.note_at_the_new(events);
        }
    }

    fn receive(&mut self, bytes: &[u8], is_to_the_new: bool) {
        if is_to_the_new {
            self.at_the_new(|joining| joining.receive(bytes, LATER));
        } else {
            self.at_the_approving(|approving, now| approving.receive(bytes, now));
        }
    }

    fn take_the_first(&mut self, is_to_the_new: bool) -> Result<Vec<u8>, String> {
        let line = if is_to_the_new {
            &mut self.to_the_new
        } else {
            &mut self.to_the_approving
        };
        line.pop_front()
            .ok_or_else(|| "no message is on the way".to_owned())
    }

    fn show_a_code(&mut self) {
        let room = u16::try_from(self.codes.len()).unwrap();
        let code = Code::draw(room).unwrap();
        self.codes.push(code.shown().to_string());
        self.approving = Some(Approving::begin(code, self.now));
    }

    fn type_the_code(&mut self, number: Number) {
        let code = self.code_numbered(number);
        let (joining, first) = Joining::begin(&code, self.new.card.clone());
        self.joining = Some(joining);
        self.is_invited = false;
        self.to_the_approving.push_back(first);
    }

    fn exchange_of_a_stranger(&self, is_to_the_new: bool) -> Vec<u8> {
        let room = u16::try_from(self.codes.len()).unwrap();
        let shown = Code::typed(self.codes.last().map_or("", String::as_str));
        let code = shown.map_or_else(
            |_| Code::draw(room).unwrap(),
            |code| another_code_than(&code),
        );
        if !is_to_the_new {
            return Joining::begin(&code, self.new.card.clone()).1;
        }
        match Approving::begin(code, self.now)
            .entered(self.now)
            .as_slice()
        {
            [ApprovingEvent::Send(bytes)] => bytes.clone(),
            events => panic!("a stranger begins with {events:?}"),
        }
    }

    fn make_up(&mut self, act: &Act) {
        let bytes = match act.kind.as_str() {
            "exchange" => self.exchange_of_a_stranger(act.is_to_the_new),
            "handshake" => HANDSHAKE_OF_NOBODY.to_vec(),
            "introduction" | "record" | "joined" => SEALED_BY_NOBODY.to_vec(),
            kind => panic!("the model makes up the kind {kind}"),
        };
        self.receive(&bytes, act.is_to_the_new);
    }

    fn approve(&mut self) -> Result<(), String> {
        let card = self.introduced.clone().ok_or("nobody was introduced")?;
        let approval = Approval {
            card,
            administrator: false,
        };
        let statement = self
            .member
            .states(self.record.group(), Body::Approve(approval));
        self.record.take(vec![statement]);
        let events = self
            .approving
            .as_mut()
            .unwrap()
            .approve(&self.record, self.member.id())
            .map_err(|failure| format!("the approval fails: {failure:?}"))?;
        self.note_at_the_approving(events);
        Ok(())
    }

    fn join(&mut self) -> Result<(), String> {
        let events = self
            .joining
            .as_mut()
            .unwrap()
            .joined()
            .map_err(|failure| format!("the joining fails: {failure:?}"))?;
        self.has_joined = true;
        self.note_at_the_new(events);
        Ok(())
    }

    fn cut(&mut self) {
        self.at_the_approving(|approving, _| approving.lost_the_relay());
        self.at_the_new(Joining::lost_the_relay);
        self.to_the_approving.clear();
        self.to_the_new.clear();
    }

    fn take(&mut self, act: &Act, world: &World) -> Result<(), String> {
        match act.name.as_str() {
            "showACode" => self.show_a_code(),
            "typeTheCode" => self.type_the_code(world.joining.code),
            "enterTheRoom" => self.at_the_approving(Approving::entered),
            "pass" => {
                let bytes = self.take_the_first(act.is_to_the_new)?;
                self.receive(&bytes, act.is_to_the_new);
            }
            "change" => {
                self.take_the_first(act.is_to_the_new)?;
                self.receive(&CHANGED_ON_THE_WAY, act.is_to_the_new);
            }
            "holdBack" => {
                self.take_the_first(act.is_to_the_new)?;
            }
            "makeUp" => self.make_up(act),
            "approve" => return self.approve(),
            "refuse" => self.at_the_approving(|approving, _| approving.refuse()),
            "join" => return self.join(),
            "cancelAtTheNew" => self.at_the_new(Joining::cancel),
            "cut" => self.cut(),
            "passHalfOfTheTime" => {
                self.now += HALF_OF_THE_TIME;
                self.at_the_approving(Approving::tick);
            }
            act => panic!("the replay has no act {act}"),
        }
        Ok(())
    }

    fn shown(&self) -> Shown {
        let approving = self.approving.as_ref();
        let joining = self.joining.as_ref();
        let joining_goes_on = joining.is_some_and(|joining| !joining.is_over());
        Shown {
            approving: End {
                goes_on: approving.is_some_and(|approving| !approving.is_over()),
                asks_the_person: approving
                    .is_some_and(|approving| approving.may_be_approved(self.now)),
                messages_to_it: self.to_the_approving.len(),
            },
            joining: End {
                goes_on: joining_goes_on,
                asks_the_person: self.is_invited && joining_goes_on,
                messages_to_it: self.to_the_new.len(),
            },
            is_the_new_device_approved: self.record.admits(self.new.id(), LATER),
            has_the_new_device_joined: self.has_joined,
        }
    }
}

fn goes_on(step: &str) -> bool {
    !matches!(step, "none" | "over")
}

fn shown_in_the_model(world: &World) -> Shown {
    let approved = &world.approving.approved.items;
    Shown {
        approving: End {
            goes_on: goes_on(&world.approving.step),
            asks_the_person: world.approving.step == "asking",
            messages_to_it: world.line.to_the_approving.len(),
        },
        joining: End {
            goes_on: goes_on(&world.joining.step),
            asks_the_person: world.joining.step == "asking",
            messages_to_it: world.line.to_the_new.len(),
        },
        is_the_new_device_approved: approved.iter().any(|name| name == "new"),
        has_the_new_device_joined: world.joining.group == "approving",
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    let mut replayed = Replayed::new();
    for (index, state) in states.iter().enumerate().skip(1) {
        let act: Act = state.read("last");
        let world: World = state.read("world");
        let step = format!(
            "step {index} ({} {} with the code {:?})",
            act.name, act.kind, world.approving.entry
        );
        replayed
            .take(&act, &world)
            .map_err(|difference| format!("{step}: {difference}"))?;
        let expected = shown_in_the_model(&world);
        let shown = replayed.shown();
        if shown != expected {
            return Err(format!(
                "{step}: the model holds {expected:?}; the two ends hold {shown:?}"
            ));
        }
    }
    Ok(())
}

#[test]
fn two_ends_do_what_the_model_does_with_a_relay_that_meddles() {
    PAIRING.is_what_the_code_does(
        ("pairingToReplay", "step"),
        &[
            "begin",
            "showACode",
            "typeTheCode",
            "enterTheRoom",
            "pass",
            "change",
            "holdBack",
            "makeUp",
            "cancelAtTheNew",
            "cut",
            "passHalfOfTheTime",
        ],
    );
}

#[test]
fn two_ends_do_what_the_model_does_up_to_the_joining() {
    PAIRING.is_what_the_code_does(
        ("pairingToReplay", "stepOfTheEnds"),
        &[
            "begin",
            "showACode",
            "typeTheCode",
            "enterTheRoom",
            "pass",
            "approve",
            "refuse",
            "join",
        ],
    );
}

#[test]
fn two_ends_do_not_do_what_a_model_without_a_safeguard_does() {
    PAIRING.is_not_what_the_code_does_in(&[
        "proofThatIsNotChecked",
        "codeThatAllowsMoreProofs",
        "codeThatNeverEnds",
        "nameBeforeTheProof",
        "introductionOfAnybody",
        "recordBeforeTheApproval",
    ]);
}
