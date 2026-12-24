#![cfg(test)]

use hanji_channel::ChannelSecret;
use hanji_trust::{
    Act, ActNumber, Approval, Body, Card, DeviceId, Draft, Founding, GroupId, GroupKind, Keys,
    Record, Removal, Signature, SignedAct, SigningKey, Statement, Widening,
};
use p256::ecdsa::signature::Signer;

pub const GROUP_OF_A_FOUNDING: GroupId = GroupId::from_bytes([0; 32]);

const NUMBER_OF_ANOTHER_HOLDER: ActNumber = ActNumber::from_bytes([9; 16]);

#[derive(Clone)]
pub struct Person {
    pub card: Card,
    pub approval: p256::ecdsa::SigningKey,
}

pub struct Device {
    pub person: Person,
    key: p256::ecdsa::SigningKey,
    secret: [u8; 32],
}

pub fn signing_key(number: u8, which: u8) -> p256::ecdsa::SigningKey {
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

pub fn approve(card: &Card) -> Body {
    Body::Approve(Approval {
        card: card.clone(),
        administrator: false,
    })
}

pub fn remove(device: DeviceId) -> Body {
    Body::Remove(Removal {
        device,
        kept: Vec::new(),
    })
}

impl Person {
    pub fn id(&self) -> DeviceId {
        self.card.identity()
    }

    pub fn founding(&self, kind: GroupKind) -> Body {
        Body::Found(Founding {
            kind,
            name: match kind {
                GroupKind::Personal => String::new(),
                GroupKind::Organisation => "플랜드".to_owned(),
            },
            founder: self.card.clone(),
        })
    }

    pub fn states(
        &self,
        (group, body): (GroupId, Body),
        (signed_at, number): (u64, ActNumber),
    ) -> Statement {
        let draft = Draft {
            group,
            signer: self.id(),
            signed_at,
            number,
            body,
        };
        let signature = sign(&self.approval, &draft.text().unwrap());
        draft.signed_with(&signature).unwrap()
    }

    pub fn widens(&self, widening: Widening, number: ActNumber) -> Act {
        let signature = sign(&self.approval, &widening.text(number));
        Act::Widen(SignedAct {
            widening,
            number,
            signature,
        })
    }
}

impl Device {
    pub fn named(name: &str, number: u8) -> Self {
        let (secret, channel) = ChannelSecret::make().unwrap();
        let (key, approval) = (signing_key(number, 3), signing_key(number, 4));
        let keys = Keys::new(public_part(&key), public_part(&approval), channel).unwrap();
        Self {
            person: Person {
                card: Card::new(keys, name.to_owned()).unwrap(),
                approval,
            },
            key,
            secret: *secret.bytes(),
        }
    }

    pub fn with_the_device_key_of(&self, other: &Self) -> Self {
        Self {
            person: self.person.clone(),
            key: other.key.clone(),
            secret: self.secret,
        }
    }

    pub fn id(&self) -> DeviceId {
        self.person.id()
    }

    pub fn card(&self) -> &Card {
        &self.person.card
    }

    pub fn secret(&self) -> ChannelSecret {
        ChannelSecret::from_bytes(self.secret)
    }

    pub fn proves(&self, text: &[u8]) -> Signature {
        sign(&self.key, text)
    }

    pub fn founds(&self, kind: GroupKind, at: u64) -> Record {
        let founding = (GROUP_OF_A_FOUNDING, self.person.founding(kind));
        let founded = self.person.states(founding, (at, NUMBER_OF_ANOTHER_HOLDER));
        Record::founded_by(founded).unwrap()
    }

    pub fn states_elsewhere(&self, group: GroupId, (body, at): (Body, u64)) -> Statement {
        self.person
            .states((group, body), (at, NUMBER_OF_ANOTHER_HOLDER))
    }
}
