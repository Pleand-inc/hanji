#![cfg(test)]

use hanji_channel::{
    Allowance, Asking, AskingEvent, Channel, ChannelEvent, ChannelSecret, Computer, KnownRequest,
    Message, Openings, ProvenOpening,
};
use hanji_trust::{
    ActNumber, Approval, Body, Card, ChannelKey, DeviceId, Draft, Founding, GroupId, GroupKind,
    Keys, Record, Removal, Signature, SigningKey, Statement,
};
use p256::ecdsa::signature::Signer;

pub const START: u64 = 1_800_000_000;
pub const LATER: u64 = START + 1_000;

#[derive(Clone)]
pub struct SecretKeys {
    pub device: p256::ecdsa::SigningKey,
    pub approval: p256::ecdsa::SigningKey,
}

#[derive(Clone)]
pub struct Device {
    pub card: Card,
    pub keys: SecretKeys,
    secret: [u8; 32],
}

fn signing_key(number: u8, which: u8) -> p256::ecdsa::SigningKey {
    let mut scalar = [0; 32];
    scalar[28] = which;
    scalar[31] = number;
    p256::ecdsa::SigningKey::from_slice(&scalar).unwrap()
}

pub fn public_part(key: &p256::ecdsa::SigningKey) -> SigningKey {
    let point = key.verifying_key().to_sec1_point(false);
    SigningKey::from_bytes(point.as_bytes().try_into().unwrap()).unwrap()
}

pub fn sign(key: &p256::ecdsa::SigningKey, text: &[u8]) -> Signature {
    let signature: p256::ecdsa::Signature = key.sign(text);
    Signature::from_bytes(signature.to_bytes().into())
}

impl Device {
    pub fn new(number: u8, name: &str) -> Self {
        let (secret, channel) = ChannelSecret::make().unwrap();
        let (device, approval) = (signing_key(number, 1), signing_key(number, 2));
        Self {
            card: card_of((&device, &approval), channel, name),
            keys: SecretKeys { device, approval },
            secret: *secret.bytes(),
        }
    }

    pub fn id(&self) -> DeviceId {
        self.card.identity()
    }

    pub fn secret(&self) -> ChannelSecret {
        ChannelSecret::from_bytes(self.secret)
    }

    pub fn with_the_channel_secret_of(&self, other: &Self) -> Self {
        Self {
            secret: other.secret,
            ..self.clone()
        }
    }

    pub fn with_the_device_key_of(&self, other: &Self) -> Self {
        Self {
            keys: SecretKeys {
                device: other.keys.device.clone(),
                approval: self.keys.approval.clone(),
            },
            ..self.clone()
        }
    }

    pub fn states(&self, group: GroupId) -> impl Fn(u64, Body) -> Statement {
        move |signed_at, body| {
            let draft = Draft {
                group,
                signer: self.id(),
                signed_at,
                number: ActNumber::from_bytes([1; 16]),
                body,
            };
            let signature = sign(&self.keys.approval, &draft.text().unwrap());
            draft.signed_with(&signature).unwrap()
        }
    }

    pub fn founds_a_personal_group(&self) -> Record {
        let founding = Founding {
            kind: GroupKind::Personal,
            name: String::new(),
            founder: self.card.clone(),
        };
        let none = GroupId::from_bytes([0; 32]);
        Record::founded_by(self.states(none)(START, Body::Found(founding))).unwrap()
    }

    pub fn approves(&self, record: &mut Record, new: &Card) -> Statement {
        let signed_at = START + u64::try_from(record.count_of_statements()).unwrap();
        let approval = Approval {
            card: new.clone(),
            administrator: false,
        };
        let statement = self.states(record.group())(signed_at, Body::Approve(approval));
        record.take(vec![statement.clone()]);
        statement
    }

    pub fn removes(&self, record: &mut Record, device: DeviceId) {
        let removal = Removal {
            device,
            kept: Vec::new(),
        };
        let statement = self.states(record.group())(START + 500, Body::Remove(removal));
        record.take(vec![statement]);
    }
}

pub fn card_of(
    (device, approval): (&p256::ecdsa::SigningKey, &p256::ecdsa::SigningKey),
    channel: ChannelKey,
    name: &str,
) -> Card {
    let keys = Keys::new(public_part(device), public_part(approval), channel).unwrap();
    Card::new(keys, name.to_owned()).unwrap()
}

pub struct TwoComputers {
    pub laptop: Device,
    pub office: Device,
    pub record: Record,
}

pub fn two_computers() -> TwoComputers {
    let (laptop, office) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut record = office.founds_a_personal_group();
    office.approves(&mut record, &laptop.card);
    TwoComputers {
        laptop,
        office,
        record,
    }
}

impl TwoComputers {
    pub fn asks(&self, now: u64) -> (Asking, Vec<u8>) {
        self.asks_as(&self.laptop, now)
    }

    pub fn asks_as(&self, asking: &Device, now: u64) -> (Asking, Vec<u8>) {
        let computer = Computer {
            group: self.record.group(),
            own: asking.id(),
            card: self.office.card.clone(),
        };
        Asking::begin(&computer, &asking.secret(), now).unwrap()
    }

    pub fn openings(&self) -> Openings {
        Openings::at(self.office.id(), self.office.secret())
    }

    pub fn known(&self, bytes: &[u8]) -> Option<KnownRequest> {
        let Ok(Message::Request(request)) = Message::read(bytes) else {
            return None;
        };
        if request.call.group != self.record.group() {
            return None;
        }
        let card = self.record.card_of(request.call.asking)?;
        KnownRequest::of(request, card)
    }

    pub fn proven(&self, openings: &mut Openings, now: u64) -> (Asking, ProvenOpening) {
        let (mut asking, request) = self.asks(now);
        let answer = openings
            .take_a_request(&self.known(&request).unwrap(), now)
            .unwrap();
        let proof = proof_after(&mut asking, &answer, &self.laptop).unwrap();
        let proven = takes_a_proof(openings, &proof, now).unwrap();
        (asking, proven)
    }

    pub fn open(&self, now: u64) -> (Channel, Channel) {
        let (mut asking, proven) = self.proven(&mut self.openings(), now);
        let signature = sign(&self.office.keys.device, &proven.text_to_sign());
        let (holder, proof) = proven.open(&signature, now).unwrap();
        let event = asking.receive(&Message::read(&proof).unwrap(), now);
        let Some(AskingEvent::Opened(viewer)) = event else {
            panic!("the channel did not open");
        };
        (*viewer, holder)
    }
}

pub fn proof_after(asking: &mut Asking, answer: &[u8], signer: &Device) -> Option<Vec<u8>> {
    let in_time = asking.is_given_up_at() - 1;
    match asking.receive(&Message::read(answer).ok()?, in_time) {
        Some(AskingEvent::Sign(text)) => {
            Some(asking.prove(&sign(&signer.keys.device, &text)).unwrap())
        }
        Some(AskingEvent::Opened(_) | AskingEvent::Ended(_)) | None => None,
    }
}

pub fn takes_a_proof(openings: &mut Openings, bytes: &[u8], now: u64) -> Option<ProvenOpening> {
    match Message::read(bytes) {
        Ok(Message::Frame(frame)) => openings.take_a_proof(&frame, now),
        Ok(_) | Err(_) => None,
    }
}

pub fn content_of(frame: &[u8]) -> Vec<u8> {
    match Message::read(frame) {
        Ok(Message::Frame(carried)) => carried.content,
        Ok(_) | Err(_) => panic!("this is no frame of a channel"),
    }
}

pub fn frames_of(channel: &mut Channel, now: u64) -> Vec<Vec<u8>> {
    let mut frames = Vec::new();
    while let Some(frame) = channel.next_frame(Allowance::EveryFrame, now).unwrap() {
        frames.push(content_of(&frame));
    }
    frames
}

pub fn pass(from: &mut Channel, to: &mut Channel, now: u64) -> Vec<ChannelEvent> {
    frames_of(from, now)
        .iter()
        .flat_map(|frame| to.receive(frame, now))
        .collect()
}

pub fn data_in(events: &[ChannelEvent]) -> Vec<u8> {
    events
        .iter()
        .filter_map(|event| match event {
            ChannelEvent::Data(bytes) => Some(bytes.as_slice()),
            ChannelEvent::Statements(_)
            | ChannelEvent::OpenTheNext
            | ChannelEvent::Ended(_)
            | ChannelEvent::Cut => None,
        })
        .collect::<Vec<_>>()
        .concat()
}

pub fn handles(channel: &mut Channel, events: &[ChannelEvent], now: u64) -> Vec<u8> {
    let bytes = data_in(events);
    channel.handled(bytes.len(), now);
    bytes
}
