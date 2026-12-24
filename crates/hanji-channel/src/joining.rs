use crate::code::Code;
use crate::failure::Failure;
use crate::noise::{Side, message_of, takes_the_message};
use crate::room::{
    Exchange, Opened, PairingEnd, ProvenLine, RoomMessage, Whole, WholeKind, end_from_the_other,
    end_told_in, whole_of_an_end,
};
use hanji_trust::bytes::{Unreadable, array_at_the_start};
use hanji_trust::{Card, DeviceId, Purpose, Record, Signature, statements_in};
use snow::HandshakeState;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TextsToSign {
    pub for_the_device_key: Vec<u8>,
    pub for_the_approval_key: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Invitation {
    pub record: Record,
    pub approving: DeviceId,
}

#[derive(Clone, Debug)]
pub enum JoiningEvent {
    Send(Vec<u8>),
    Sign(Box<TextsToSign>),
    AskThePerson(Box<Invitation>),
    Ended(PairingEnd),
}

enum Step {
    Exchanging(Box<Exchange>),
    Confirming(Box<HandshakeState>),
    Signing(Box<ProvenLine>),
    WaitingForTheRecord(Box<ProvenLine>),
    Asking(Box<ProvenLine>),
    Over,
}

pub struct Joining {
    card: Card,
    step: Step,
}

impl Joining {
    #[must_use]
    pub fn begin(code: &Code, card: Card) -> (Self, Vec<u8>) {
        let (exchange, message) = Exchange::begin(code, Side::Asking);
        let joining = Self {
            card,
            step: Step::Exchanging(Box::new(exchange)),
        };
        (joining, message.to_bytes())
    }

    #[must_use]
    pub const fn is_over(&self) -> bool {
        matches!(self.step, Step::Over)
    }

    pub fn left(&mut self) -> Vec<JoiningEvent> {
        self.over(PairingEnd::OtherEndLeft)
    }

    pub fn lost_the_relay(&mut self) -> Vec<JoiningEvent> {
        self.over(PairingEnd::PairingBroken)
    }

    fn over(&mut self, end: PairingEnd) -> Vec<JoiningEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Over => Vec::new(),
            Step::Exchanging(_)
            | Step::Confirming(_)
            | Step::Signing(_)
            | Step::WaitingForTheRecord(_)
            | Step::Asking(_) => vec![JoiningEvent::Ended(end)],
        }
    }

    pub fn receive(&mut self, bytes: &[u8], unix_time: u64) -> Vec<JoiningEvent> {
        let message = RoomMessage::read(bytes);
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Over => Vec::new(),
            Step::Exchanging(exchange) => self.exchange(*exchange, message),
            Step::Confirming(handshake) => self.confirm(*handshake, message),
            Step::Signing(mut line) | Step::Asking(mut line) => {
                vec![JoiningEvent::Ended(end_from_the_other(&mut line, message))]
            }
            Step::WaitingForTheRecord(line) => match message {
                Ok(RoomMessage::Sealed(sealed)) => self.take(line, (&sealed, unix_time)),
                Ok(
                    RoomMessage::Exchange(_) | RoomMessage::Handshake(_) | RoomMessage::Ended(_),
                )
                | Err(_) => vec![JoiningEvent::Ended(PairingEnd::PairingBroken)],
            },
        }
    }

    fn exchange(
        &mut self,
        exchange: Exchange,
        message: Result<RoomMessage, Unreadable>,
    ) -> Vec<JoiningEvent> {
        let handshake = match message {
            Ok(RoomMessage::Exchange(content)) => exchange.finish(&content, Side::Asking),
            Ok(RoomMessage::Ended(end)) => return vec![JoiningEvent::Ended(end)],
            Ok(RoomMessage::Handshake(_) | RoomMessage::Sealed(_)) | Err(_) => Ok(None),
        };
        let Ok(Some(mut handshake)) = handshake else {
            return told(PairingEnd::CodeDidNotMatch);
        };
        let Ok(proof) = message_of(&mut handshake) else {
            return told(PairingEnd::PairingBroken);
        };
        self.step = Step::Confirming(Box::new(handshake));
        vec![JoiningEvent::Send(RoomMessage::Handshake(proof).to_bytes())]
    }

    fn confirm(
        &mut self,
        mut handshake: HandshakeState,
        message: Result<RoomMessage, Unreadable>,
    ) -> Vec<JoiningEvent> {
        let is_proven = match message {
            Ok(RoomMessage::Handshake(content)) => takes_the_message(&mut handshake, &content),
            Ok(RoomMessage::Ended(end)) => return vec![JoiningEvent::Ended(end)],
            Ok(RoomMessage::Exchange(_) | RoomMessage::Sealed(_)) | Err(_) => false,
        };
        if !is_proven {
            return told(PairingEnd::CodeDidNotMatch);
        }
        let signing = ProvenLine::after(handshake).and_then(|line| {
            let texts = TextsToSign {
                for_the_device_key: line.text_of(Purpose::DeviceKeyInAPairing, &self.card)?,
                for_the_approval_key: line.text_of(Purpose::ApprovalKeyInAPairing, &self.card)?,
            };
            Ok((line, texts))
        });
        match signing {
            Ok((line, texts)) => {
                self.step = Step::Signing(Box::new(line));
                vec![JoiningEvent::Sign(Box::new(texts))]
            }
            Err(_) => told(PairingEnd::PairingBroken),
        }
    }

    pub fn introduce(
        &mut self,
        by_the_device_key: &Signature,
        by_the_approval_key: &Signature,
    ) -> Result<Vec<JoiningEvent>, Failure> {
        let Step::Signing(line) = &mut self.step else {
            return Err(Failure::NotItsTurn);
        };
        let messages = line.seal(&Whole {
            kind: WholeKind::Introduction,
            content: [
                by_the_device_key.bytes().as_slice(),
                by_the_approval_key.bytes(),
                &self.card.to_bytes().map_err(Failure::NotWritten)?,
            ]
            .concat(),
        })?;
        if let Step::Signing(line) = std::mem::replace(&mut self.step, Step::Over) {
            self.step = Step::WaitingForTheRecord(line);
        }
        Ok(messages.into_iter().map(JoiningEvent::Send).collect())
    }

    fn take(
        &mut self,
        mut line: Box<ProvenLine>,
        (sealed, unix_time): (&[u8], u64),
    ) -> Vec<JoiningEvent> {
        match line.open(sealed) {
            Opened::Piece => {
                self.step = Step::WaitingForTheRecord(line);
                Vec::new()
            }
            Opened::Whole(Whole {
                kind: WholeKind::Record,
                content,
            }) => {
                if let Some(invitation) = self.invitation_in(&content, unix_time) {
                    self.step = Step::Asking(line);
                    vec![JoiningEvent::AskThePerson(Box::new(invitation))]
                } else {
                    sealed_end(&mut line, PairingEnd::RecordNotValid)
                }
            }
            Opened::Whole(whole) => vec![JoiningEvent::Ended(end_told_in(&whole))],
            Opened::Broken => vec![JoiningEvent::Ended(PairingEnd::PairingBroken)],
        }
    }

    fn invitation_in(&self, content: &[u8], unix_time: u64) -> Option<Invitation> {
        let (approving, statements) = array_at_the_start(content).ok()?;
        let approving = DeviceId::from_bytes(approving);
        let record = Record::of(statements_in(statements)).ok()?;
        let admits_both =
            record.admits(approving, unix_time) && record.admits(self.card.identity(), unix_time);
        admits_both.then_some(Invitation { record, approving })
    }

    pub fn joined(&mut self) -> Result<Vec<JoiningEvent>, Failure> {
        let Step::Asking(line) = &mut self.step else {
            return Err(Failure::NotItsTurn);
        };
        let messages = line.seal(&Whole {
            kind: WholeKind::Joined,
            content: Vec::new(),
        })?;
        self.step = Step::Over;
        Ok(messages.into_iter().map(JoiningEvent::Send).collect())
    }

    pub fn cancel(&mut self) -> Vec<JoiningEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Over => Vec::new(),
            Step::Exchanging(_) | Step::Confirming(_) => told(PairingEnd::Cancelled),
            Step::Signing(mut line)
            | Step::WaitingForTheRecord(mut line)
            | Step::Asking(mut line) => sealed_end(&mut line, PairingEnd::Cancelled),
        }
    }
}

fn told(end: PairingEnd) -> Vec<JoiningEvent> {
    vec![
        JoiningEvent::Send(RoomMessage::Ended(end).to_bytes()),
        JoiningEvent::Ended(end),
    ]
}

fn sealed_end(line: &mut ProvenLine, end: PairingEnd) -> Vec<JoiningEvent> {
    line.seal(&whole_of_an_end(end))
        .unwrap_or_default()
        .into_iter()
        .map(JoiningEvent::Send)
        .chain([JoiningEvent::Ended(end)])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Joining, JoiningEvent, Step};
    use crate::noise::{
        ChannelSecret, Side, handshake_of_a_pairing, message_of, takes_the_message,
    };
    use crate::room::{Opened, PairingEnd, ProvenLine, RoomMessage, Whole, WholeKind, end_told_in};
    use hanji_trust::{
        ActNumber, Approval, Body, Card, Draft, Founding, GroupId, GroupKind, Keys, Signature,
        SigningKey, Statement, bytes_of_statements,
    };
    use p256::ecdsa::signature::Signer;

    const FOUNDED_AT: u64 = 1_800_000_000;
    const NO_GROUP_YET: GroupId = GroupId::from_bytes([0; 32]);

    fn secret_of(number: u8) -> p256::ecdsa::SigningKey {
        let mut scalar = [0; 32];
        scalar[31] = number;
        p256::ecdsa::SigningKey::from_slice(&scalar).unwrap()
    }

    fn public_part(secret: &p256::ecdsa::SigningKey) -> SigningKey {
        let point = secret.verifying_key().to_sec1_point(false);
        SigningKey::from_bytes(point.as_bytes().try_into().unwrap()).unwrap()
    }

    fn card_with(device_key: u8, name: &str) -> Card {
        let approval_key = device_key + 1;
        let keys = Keys::new(
            public_part(&secret_of(device_key)),
            public_part(&secret_of(approval_key)),
            ChannelSecret::make().unwrap().1,
        );
        Card::new(keys.unwrap(), name.to_owned()).unwrap()
    }

    fn signed_by_the_member(member: &Card, group: GroupId, body: Body) -> Statement {
        let draft = Draft {
            group,
            signer: member.identity(),
            signed_at: FOUNDED_AT,
            number: ActNumber::from_bytes([1; 16]),
            body,
        };
        let signature: p256::ecdsa::Signature = secret_of(2).sign(&draft.text().unwrap());
        let signature = Signature::from_bytes(signature.to_bytes().into());
        draft.signed_with(&signature).unwrap()
    }

    fn proven_lines() -> (ProvenLine, ProvenLine) {
        let mut asking = handshake_of_a_pairing(&[7; 32], b"room", Side::Asking).unwrap();
        let mut answering = handshake_of_a_pairing(&[7; 32], b"room", Side::Answering).unwrap();
        let first = message_of(&mut asking).unwrap();
        assert!(takes_the_message(&mut answering, &first));
        let second = message_of(&mut answering).unwrap();
        assert!(takes_the_message(&mut asking, &second));
        (
            ProvenLine::after(asking).unwrap(),
            ProvenLine::after(answering).unwrap(),
        )
    }

    fn end_told_to_the_member(line: &mut ProvenLine, bytes: &[u8]) -> PairingEnd {
        let Ok(RoomMessage::Sealed(sealed)) = RoomMessage::read(bytes) else {
            panic!("the end is told in the open");
        };
        let Opened::Whole(whole) = line.open(&sealed) else {
            panic!("the end is not told whole");
        };
        end_told_in(&whole)
    }

    #[test]
    fn a_record_without_its_founding_or_with_an_approval_of_other_keys_is_not_shown() {
        let (member, new) = (card_with(1, "맥 미니"), card_with(3, "집 맥북"));
        let founding = Body::Found(Founding {
            kind: GroupKind::Personal,
            name: String::new(),
            founder: member.clone(),
        });
        let founded = signed_by_the_member(&member, NO_GROUP_YET, founding);
        let approval_of = |card: Card| {
            let approval = Approval {
                card,
                administrator: false,
            };
            signed_by_the_member(&member, founded.group(), Body::Approve(approval))
        };
        let (approved, of_other_keys) = (
            approval_of(new.clone()),
            approval_of(card_with(5, "집 맥북")),
        );
        for (given, is_shown) in [
            (vec![founded.clone(), approved.clone()], true),
            (vec![approved], false),
            (vec![founded.clone(), of_other_keys], false),
        ] {
            let (of_the_new_device, mut of_the_member) = proven_lines();
            let mut joining = Joining {
                card: new.clone(),
                step: Step::WaitingForTheRecord(Box::new(of_the_new_device)),
            };
            let statements = bytes_of_statements(&given);
            let record = Whole {
                kind: WholeKind::Record,
                content: [member.identity().bytes().as_slice(), &statements].concat(),
            };
            let sealed = of_the_member.seal(&record).unwrap();
            let events = joining.receive(&sealed[0], FOUNDED_AT + 1);
            if is_shown {
                assert!(matches!(events.as_slice(), [JoiningEvent::AskThePerson(_)]));
                continue;
            }
            let [
                JoiningEvent::Send(told),
                JoiningEvent::Ended(PairingEnd::RecordNotValid),
            ] = events.as_slice()
            else {
                panic!("a record that is not valid gave {events:?}");
            };
            let told = end_told_to_the_member(&mut of_the_member, told);
            assert_eq!(told, PairingEnd::RecordNotValid);
            assert!(joining.is_over());
        }
    }
}
