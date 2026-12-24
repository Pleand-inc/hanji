#![cfg(test)]

use hanji_trust::{
    Act, ActNumber, Approval, Body, Card, ChannelKey, DeviceId, Draft, Founding, GroupId,
    GroupKind, Keys, Moment, Record, Removal, Signature, SignedAct, SigningKey, Statement,
    StatementId, Trust, UnknownKind, Widening,
};
use p256::ecdsa::signature::Signer;

pub const DAY: u64 = 86_400;
pub const START: u64 = 1_800_000_000;

#[derive(Clone)]
struct PrivateKeys {
    device: p256::ecdsa::SigningKey,
    approval: p256::ecdsa::SigningKey,
}

#[derive(Clone)]
pub struct Device {
    pub card: Card,
    private: PrivateKeys,
}

fn secret(number: u16, which: u8) -> p256::ecdsa::SigningKey {
    let mut scalar = [0; 32];
    scalar[28] = which;
    scalar[30..].copy_from_slice(&number.to_be_bytes());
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
    pub fn new(number: u16, name: &str) -> Self {
        let private = PrivateKeys {
            device: secret(number, 1),
            approval: secret(number, 2),
        };
        let mut channel = [3; 32];
        channel[..2].copy_from_slice(&number.to_be_bytes());
        let keys = Keys::new(
            public_part(&private.device),
            public_part(&private.approval),
            ChannelKey::from_bytes(channel),
        )
        .unwrap();
        Self {
            card: Card::new(keys, name.to_owned()).unwrap(),
            private,
        }
    }

    pub fn id(&self) -> DeviceId {
        self.card.identity()
    }

    pub fn signs_with_the_approval_key(&self, text: &[u8]) -> Signature {
        sign(&self.private.approval, text)
    }

    pub fn signs_with_the_device_key(&self, text: &[u8]) -> Signature {
        sign(&self.private.device, text)
    }

    pub fn draft(&self, group: GroupId) -> impl Fn(u64, Body) -> Draft {
        move |signed_at, body| Draft {
            group,
            signer: self.id(),
            signed_at,
            number: number(1),
            body,
        }
    }

    pub fn states(&self, group: GroupId) -> impl Fn(u64, Body) -> Statement {
        move |signed_at, body| self.signs(&self.draft(group)(signed_at, body))
    }

    pub fn signs(&self, draft: &Draft) -> Statement {
        let signature = self.signs_with_the_approval_key(&draft.text().unwrap());
        draft.signed_with(&signature).unwrap()
    }

    pub fn founds(&self, kind: GroupKind, name: &str) -> Statement {
        let founding = Founding {
            kind,
            name: name.to_owned(),
            founder: self.card.clone(),
        };
        self.states(GroupId::from_bytes([0; 32]))(START, Body::Found(founding))
    }

    pub fn acts(&self, widening: Widening, number: ActNumber) -> Act {
        let signature = self.signs_with_the_approval_key(&widening.text(number));
        Act::Widen(SignedAct {
            widening,
            number,
            signature,
        })
    }
}

pub fn number(which: u8) -> ActNumber {
    ActNumber::from_bytes([which; 16])
}

pub fn approve(device: &Device) -> Body {
    Body::Approve(Approval {
        card: device.card.clone(),
        administrator: false,
    })
}

pub fn approve_as_administrator(device: &Device) -> Body {
    Body::Approve(Approval {
        card: device.card.clone(),
        administrator: true,
    })
}

pub fn make_administrator(device: &Device) -> Body {
    Body::MakeAdministrator(device.id())
}

pub fn renew(devices: &[&Device]) -> Body {
    Body::Renew(devices.iter().map(|device| device.id()).collect())
}

pub fn remove(device: &Device) -> Body {
    remove_and_keep(device, &[])
}

pub fn remove_and_keep(device: &Device, kept: &[StatementId]) -> Body {
    Body::Remove(Removal {
        device: device.id(),
        kept: kept.to_vec(),
    })
}

pub fn of_a_later_version(may_go_on_without_it: bool) -> Body {
    Body::Unknown(UnknownKind {
        kind: 99,
        may_go_on_without_it,
        content: b"what a later version means".to_vec(),
    })
}

pub struct Group {
    pub id: GroupId,
    pub record: Record,
    pub founded: Statement,
}

impl Group {
    pub fn personal(founder: &Device) -> Self {
        Self::of(founder.founds(GroupKind::Personal, ""))
    }

    pub fn organisation(founder: &Device) -> Self {
        Self::of(founder.founds(GroupKind::Organisation, "플랜드"))
    }

    fn of(founded: Statement) -> Self {
        Self {
            id: founded.group(),
            record: Record::founded_by(founded.clone()).unwrap(),
            founded,
        }
    }

    pub fn takes(&mut self, signer: &Device) -> impl FnMut(u64, Body) -> Statement {
        move |signed_at, body| {
            let statement = signer.states(self.id)(signed_at, body);
            self.record.take(vec![statement.clone()]);
            statement
        }
    }

    pub fn members(&self) -> Vec<DeviceId> {
        members_of(&self.record, START + DAY)
    }
}

pub fn members_of(record: &Record, now: u64) -> Vec<DeviceId> {
    record
        .members_at(now)
        .into_iter()
        .map(|member| member.device)
        .collect()
}

pub fn ids(devices: &[&Device]) -> Vec<DeviceId> {
    devices.iter().map(|device| device.id()).collect()
}

pub fn at(now: u64) -> Moment {
    Moment {
        now,
        number_is_valid: true,
    }
}

pub fn holds_a_group(own: &Device, group: &Group) -> Trust {
    let act = own.acts(Widening::Join(group.record.to_bytes()), number(2));
    Trust::of_a_new_device(*own.card.keys())
        .after(&act, at(START + DAY))
        .unwrap()
}

pub fn joins(trust: &Trust, own: &Device, group: &Group) -> Trust {
    let act = own.acts(Widening::Join(group.record.to_bytes()), number(3));
    trust.after(&act, at(START + DAY)).unwrap()
}

pub fn turns_it_on(trust: &Trust, own: &Device) -> Trust {
    trust
        .after(&own.acts(Widening::TurnOn, number(4)), at(START + DAY))
        .unwrap()
}

pub fn lets_in(trust: &Trust, own: &Device, device: &Device) -> Trust {
    let act = own.acts(Widening::LetIn(device.id()), number(5));
    trust.after(&act, at(START + DAY)).unwrap()
}

pub fn states(statement: &Statement) -> Act {
    Act::State(Box::new(statement.clone()))
}
