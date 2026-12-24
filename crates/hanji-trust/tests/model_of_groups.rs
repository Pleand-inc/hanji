#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};

use hanji_trust::{
    Act, ActNumber, Answer, Approval, Body, Card, ChannelKey, DeviceId, Draft, Files, Founding,
    GroupId, GroupKind, Keys, Moment, Narrowing, Record, Removal, SECONDS_OF_A_PLACE, Signature,
    SignedAct, SigningKey, Statement, Trust, Way, Widening,
};
use p256::ecdsa::signature::Signer;
use serde::Deserialize;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const START: u64 = 1_800_000_000;
const FOUNDER: Number = Number(1);
const COMPUTERS: [Number; 3] = [Number(1), Number(2), Number(3)];
const DEVICES: [Number; 4] = [Number(1), Number(2), Number(3), Number(4)];
const STRANGER: Number = Number(4);
const KINDS: [GroupKind; 2] = [GroupKind::Personal, GroupKind::Organisation];

const GROUPS: Model = Model {
    file: "group.qnt",
    replay,
};

#[derive(Deserialize)]
struct Set<Item> {
    #[serde(rename = "#set")]
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Map<Key, Value> {
    #[serde(rename = "#map")]
    pairs: Vec<(Key, Value)>,
}

#[derive(Deserialize)]
struct ModelStatement {
    number: Number,
    group: String,
    kind: String,
    signer: Number,
    device: Number,
    kept: Set<Number>,
}

#[derive(Deserialize)]
struct ModelRecord {
    taken: Set<ModelStatement>,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Deserialize)]
struct Channel {
    computer: Number,
    device: Number,
    group: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct World {
    stated: Set<ModelStatement>,
    records: Map<Number, ModelRecord>,
    is_open: Map<Number, bool>,
    let_in: Map<Number, Set<Number>>,
    channels: Set<Channel>,
}

#[derive(Deserialize)]
struct ModelAct {
    act: String,
    computer: Number,
    device: Number,
    group: String,
    statement: Number,
    numbers: Set<Number>,
    members: Map<Number, Map<String, Set<Number>>>,
}

#[derive(Debug, PartialEq, Eq)]
struct Shown {
    statements: BTreeSet<Number>,
    members: BTreeMap<String, BTreeSet<Number>>,
    is_open: bool,
    let_in: BTreeSet<Number>,
}

struct Device {
    card: Card,
    approval: p256::ecdsa::SigningKey,
}

struct Replayed {
    devices: BTreeMap<Number, Device>,
    groups: [GroupId; 2],
    computers: BTreeMap<Number, Trust>,
    stated: BTreeMap<Number, Statement>,
    channels: BTreeSet<Channel>,
    passes: u64,
    steps: u64,
}

fn byte_of(number: Number) -> u8 {
    u8::try_from(number.0).unwrap()
}

fn secret(number: Number, which: u8) -> p256::ecdsa::SigningKey {
    let mut scalar = [0; 32];
    scalar[30] = which;
    scalar[31] = byte_of(number);
    p256::ecdsa::SigningKey::from_slice(&scalar).unwrap()
}

fn public_part(key: &p256::ecdsa::SigningKey) -> SigningKey {
    let point = key.verifying_key().to_sec1_point(false);
    SigningKey::from_bytes(point.as_bytes().try_into().unwrap()).unwrap()
}

fn group_in(groups: [GroupId; 2], name: &str) -> GroupId {
    match name {
        "personal" => groups[0],
        "organisation" => groups[1],
        name => panic!("the model has the group {name}"),
    }
}

impl Device {
    fn new(number: Number) -> Self {
        let approval = secret(number, 2);
        let keys = Keys::new(
            public_part(&secret(number, 1)),
            public_part(&approval),
            ChannelKey::from_bytes([byte_of(number); 32]),
        )
        .unwrap();
        Self {
            card: Card::new(keys, format!("device {}", number.0)).unwrap(),
            approval,
        }
    }

    fn id(&self) -> DeviceId {
        self.card.identity()
    }

    fn signs(&self, text: &[u8]) -> Signature {
        let signature: p256::ecdsa::Signature = self.approval.sign(text);
        Signature::from_bytes(signature.to_bytes().into())
    }

    fn founds(&self, kind: GroupKind) -> Record {
        let name = match kind {
            GroupKind::Personal => "",
            GroupKind::Organisation => "플랜드",
        };
        let draft = Draft {
            group: GroupId::from_bytes([0; 32]),
            signer: self.id(),
            signed_at: START,
            number: ActNumber::from_bytes([0; 16]),
            body: Body::Found(Founding {
                kind,
                name: name.to_owned(),
                founder: self.card.clone(),
            }),
        };
        let signature = self.signs(&draft.text().unwrap());
        Record::founded_by(draft.signed_with(&signature).unwrap()).unwrap()
    }
}

impl Replayed {
    fn new() -> Self {
        let devices: BTreeMap<Number, Device> = DEVICES
            .into_iter()
            .map(|number| (number, Device::new(number)))
            .collect();
        let [personal, organisation] = KINDS.map(|kind| devices[&FOUNDER].founds(kind));
        let files = Files {
            personal: Some(personal.to_bytes()),
            organisation: Some(organisation.to_bytes()),
            list: Vec::new(),
        };
        let computers = COMPUTERS
            .into_iter()
            .map(|number| {
                let own = *devices[&number].card.keys();
                (number, Trust::restored(own, &files).unwrap())
            })
            .collect();
        Self {
            groups: [personal.group(), organisation.group()],
            devices,
            computers,
            stated: BTreeMap::new(),
            channels: BTreeSet::new(),
            passes: 0,
            steps: 0,
        }
    }

    fn now(&self) -> u64 {
        START + self.passes * SECONDS_OF_A_PLACE / 2 + self.steps
    }

    fn number_of(&self, device: DeviceId) -> Number {
        self.devices
            .iter()
            .find(|(_, known)| known.id() == device)
            .map(|(number, _)| *number)
            .unwrap()
    }

    fn body_of(&self, stated: &ModelStatement) -> Body {
        let device = &self.devices[&stated.device];
        match stated.kind.as_str() {
            "approve" | "approveAsAdministrator" => Body::Approve(Approval {
                card: device.card.clone(),
                administrator: stated.kind == "approveAsAdministrator",
            }),
            "makeAdministrator" => Body::MakeAdministrator(device.id()),
            "renew" => Body::Renew(vec![device.id()]),
            "remove" => Body::Remove(Removal {
                device: device.id(),
                kept: stated
                    .kept
                    .items
                    .iter()
                    .map(|number| self.stated[number].identity())
                    .collect(),
            }),
            kind => panic!("the model has the kind {kind}"),
        }
    }

    fn statement_of(&self, stated: &ModelStatement, key: Number) -> Statement {
        let draft = Draft {
            group: group_in(self.groups, &stated.group),
            signer: self.devices[&stated.signer].id(),
            signed_at: self.now(),
            number: ActNumber::from_bytes([byte_of(stated.number); 16]),
            body: self.body_of(stated),
        };
        let signature = self.devices[&key].signs(&draft.text().unwrap());
        draft.signed_with(&signature).unwrap()
    }

    fn does(&mut self, computer: Number, act: &Act) -> Result<(), String> {
        let moment = Moment {
            now: self.now(),
            number_is_valid: true,
        };
        let trust = self.computers[&computer]
            .after(act, moment)
            .map_err(|refusal| format!("the computer refuses: {refusal:?}"))?;
        self.computers.insert(computer, trust);
        Ok(())
    }

    fn widens(&mut self, computer: Number, widening: Widening) -> Result<(), String> {
        let number = ActNumber::from_bytes(u128::from(self.steps).to_be_bytes());
        let signature = self.devices[&computer].signs(&widening.text(number));
        let act = Act::Widen(SignedAct {
            widening,
            number,
            signature,
        });
        self.does(computer, &act)
    }

    fn opens(&self, channel: &Channel) -> bool {
        let way = Way {
            group: group_in(self.groups, &channel.group),
            device: self.devices[&channel.device].id(),
        };
        match self.computers[&channel.computer].answer_to(way, self.now()) {
            Answer::Open => true,
            Answer::NotLetIn | Answer::NotAMember | Answer::Nothing => false,
        }
    }

    fn deliver(&mut self, act: &ModelAct) {
        let now = self.now();
        let statements = act
            .numbers
            .items
            .iter()
            .map(|number| self.stated[number].clone())
            .collect();
        let computer = self.computers.get_mut(&act.computer).unwrap();
        computer.take(statements, now);
    }

    fn take(&mut self, act: &ModelAct, world: &World) -> Result<(), String> {
        let stated = world
            .stated
            .items
            .iter()
            .find(|stated| stated.number == act.statement);
        let device = self.devices.get(&act.device).map(Device::id);
        match act.act.as_str() {
            "state" => {
                let stated = stated.unwrap();
                let statement = self.statement_of(stated, stated.signer);
                self.stated.insert(stated.number, statement.clone());
                return self.does(stated.signer, &Act::State(Box::new(statement)));
            }
            "makeUp" => {
                let stated = stated.unwrap();
                let statement = self.statement_of(stated, STRANGER);
                self.stated.insert(stated.number, statement);
            }
            "deliver" => self.deliver(act),
            "ask" => {
                let channel = Channel {
                    computer: act.computer,
                    device: act.device,
                    group: act.group.clone(),
                };
                if self.opens(&channel) {
                    self.channels.insert(channel);
                }
            }
            "beNamedByTheRelay" => {}
            "turnOn" => return self.widens(act.computer, Widening::TurnOn),
            "turnOff" => return self.does(act.computer, &Act::Narrow(Narrowing::TurnOff)),
            "letADeviceIn" => {
                return self.widens(act.computer, Widening::LetIn(device.unwrap()));
            }
            "takeADeviceOff" => {
                let act_of_the_owner = Act::Narrow(Narrowing::TakeOff(device.unwrap()));
                return self.does(act.computer, &act_of_the_owner);
            }
            "passFortyFiveDays" => {
                self.passes += 1;
                let now = self.now();
                for computer in self.computers.values_mut() {
                    computer.end_entries_without_a_place(now);
                }
            }
            act => panic!("the replay has no act {act}"),
        }
        Ok(())
    }

    fn end_the_channels_that_are_not_allowed(&mut self) {
        let allowed = self
            .channels
            .iter()
            .filter(|channel| self.opens(channel))
            .cloned()
            .collect();
        self.channels = allowed;
    }

    fn shown_on(&self, computer: Number) -> Shown {
        let trust = &self.computers[&computer];
        let taken: BTreeSet<_> = KINDS
            .into_iter()
            .filter_map(|kind| trust.record(kind))
            .flat_map(Record::statements)
            .map(Statement::identity)
            .collect();
        Shown {
            statements: self
                .stated
                .iter()
                .filter(|(_, statement)| taken.contains(&statement.identity()))
                .map(|(number, _)| *number)
                .collect(),
            members: self.members_on(trust),
            is_open: trust.list().is_open_to_others(),
            let_in: trust
                .list()
                .devices()
                .into_iter()
                .map(|device| self.number_of(device))
                .collect(),
        }
    }

    fn members_on(&self, trust: &Trust) -> BTreeMap<String, BTreeSet<Number>> {
        ["personal", "organisation"]
            .into_iter()
            .map(|name| {
                let members = trust
                    .record_of(group_in(self.groups, name))
                    .unwrap()
                    .members_at(self.now())
                    .into_iter()
                    .map(|member| self.number_of(member.device))
                    .collect();
                (name.to_owned(), members)
            })
            .collect()
    }
}

fn value_of<Value>(map: &Map<Number, Value>, computer: Number) -> &Value {
    map.pairs
        .iter()
        .find(|(key, _)| *key == computer)
        .map(|(_, value)| value)
        .unwrap()
}

fn numbers_in(set: &Set<Number>) -> BTreeSet<Number> {
    set.items.iter().copied().collect()
}

fn shown_in_the_model(act: &ModelAct, world: &World, computer: Number) -> Shown {
    Shown {
        members: value_of(&act.members, computer)
            .pairs
            .iter()
            .map(|(group, members)| (group.clone(), numbers_in(members)))
            .collect(),
        statements: value_of(&world.records, computer)
            .taken
            .items
            .iter()
            .map(|statement| statement.number)
            .collect(),
        is_open: *value_of(&world.is_open, computer),
        let_in: numbers_in(value_of(&world.let_in, computer)),
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    let mut replayed = Replayed::new();
    for (index, state) in states.iter().enumerate().skip(1) {
        let act: ModelAct = state.read("last");
        let world: World = state.read("world");
        let step = format!("step {index} ({} on {:?})", act.act, act.computer);
        replayed.steps += 1;
        replayed
            .take(&act, &world)
            .map_err(|difference| format!("{step}: {difference}"))?;
        replayed.end_the_channels_that_are_not_allowed();
        for computer in COMPUTERS {
            let expected = shown_in_the_model(&act, &world, computer);
            let shown = replayed.shown_on(computer);
            if shown != expected {
                return Err(format!(
                    "{step}: on the computer {computer:?} the model holds {expected:?}; the record holds {shown:?}"
                ));
            }
        }
        let expected: BTreeSet<Channel> = world.channels.items.into_iter().collect();
        if replayed.channels != expected {
            return Err(format!(
                "{step}: the model has the channels {expected:?}; the computers allow {:?}",
                replayed.channels
            ));
        }
    }
    Ok(())
}

#[test]
fn a_record_and_a_list_let_in_whom_the_model_lets_in() {
    GROUPS.is_what_the_code_does(
        ("groupsToReplay", "stepOfTheMembers"),
        &[
            "begin",
            "state",
            "makeUp",
            "deliver",
            "ask",
            "beNamedByTheRelay",
            "turnOn",
            "turnOff",
            "letADeviceIn",
            "takeADeviceOff",
            "passFortyFiveDays",
        ],
    );
}

#[test]
fn a_record_and_a_list_do_not_do_what_a_model_without_a_safeguard_does() {
    GROUPS.is_not_what_the_code_does_in(&[
        "signaturesThatAreNotChecked",
        "signersThatAreNotAskedAbout",
        "statementsThatDoNotWait",
        "removalThatALaterApprovalUndoes",
        "approvalThatOutlivesItsSigner",
        "placeThatNeverEnds",
        "channelThatOutlivesItsGround",
        "organisationThatOpensEveryComputer",
        "personalRemovalThatTheOrganisationPassesOver",
        "relayThatIsBelieved",
    ]);
}
