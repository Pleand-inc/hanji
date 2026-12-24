use crate::bytes::{
    Unreadable, array_at_the_start, byte_at_the_start, counted_at_the_start, nothing_is_left,
    with_its_length, yes_or_no_at_the_start,
};
use crate::card::{Card, text_at_the_start};
use crate::keys::{BYTES_OF_A_SIGNATURE, BYTES_OF_AN_IDENTITY, DeviceId, Signature, SigningKey};
use crate::names::MOST_BYTES_OF_A_NAME;
use crate::texts::{Purpose, digest_for, text_for};

pub const MOST_BYTES_OF_A_STATEMENT: usize = 4_096;
pub const MOST_DEVICES_OF_A_RENEWAL: usize = 64;
pub const BYTES_OF_A_NUMBER: usize = 16;

const FOUND: u8 = 1;
const APPROVE: u8 = 2;
const MAKE_ADMINISTRATOR: u8 = 3;
const RENEW: u8 = 4;
const REMOVE: u8 = 5;

const PERSONAL: u8 = 1;
const ORGANISATION: u8 = 2;

const GROUP_OF_A_FOUNDING: [u8; BYTES_OF_AN_IDENTITY] = [0; BYTES_OF_AN_IDENTITY];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct GroupId([u8; BYTES_OF_AN_IDENTITY]);

impl GroupId {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; BYTES_OF_AN_IDENTITY]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_AN_IDENTITY] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct StatementId([u8; BYTES_OF_AN_IDENTITY]);

impl StatementId {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; BYTES_OF_AN_IDENTITY]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_AN_IDENTITY] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct ActNumber([u8; BYTES_OF_A_NUMBER]);

impl ActNumber {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; BYTES_OF_A_NUMBER]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_A_NUMBER] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GroupKind {
    Personal,
    Organisation,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Founding {
    pub kind: GroupKind,
    pub name: String,
    pub founder: Card,
}

impl Founding {
    pub(crate) const fn has_the_name_it_needs(&self) -> bool {
        match self.kind {
            GroupKind::Personal => true,
            GroupKind::Organisation => !self.name.is_empty(),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Approval {
    pub card: Card,
    pub administrator: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Removal {
    pub device: DeviceId,
    pub kept: Vec<StatementId>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UnknownKind {
    pub kind: u8,
    pub may_go_on_without_it: bool,
    pub content: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Body {
    Found(Founding),
    Approve(Approval),
    MakeAdministrator(DeviceId),
    Renew(Vec<DeviceId>),
    Remove(Removal),
    Unknown(UnknownKind),
}

impl Body {
    const fn kind(&self) -> u8 {
        match self {
            Self::Found(_) => FOUND,
            Self::Approve(_) => APPROVE,
            Self::MakeAdministrator(_) => MAKE_ADMINISTRATOR,
            Self::Renew(_) => RENEW,
            Self::Remove(_) => REMOVE,
            Self::Unknown(unknown) => unknown.kind,
        }
    }

    const fn may_go_on_without_it(&self) -> bool {
        match self {
            Self::Found(_) | Self::Remove(_) => false,
            Self::Approve(_) | Self::MakeAdministrator(_) | Self::Renew(_) => true,
            Self::Unknown(unknown) => unknown.may_go_on_without_it,
        }
    }

    fn content(&self) -> Result<Vec<u8>, Unreadable> {
        match self {
            Self::Found(founding) => content_of_a_founding(founding),
            Self::Approve(approval) => Ok([
                vec![u8::from(approval.administrator)],
                approval.card.to_bytes()?,
            ]
            .concat()),
            Self::MakeAdministrator(device) => Ok(device.bytes().to_vec()),
            Self::Renew(devices) => {
                let Ok(count) = u8::try_from(devices.len()) else {
                    return Err(Unreadable::CountOutOfBounds);
                };
                let mut content = vec![count];
                content.extend(devices.iter().flat_map(DeviceId::bytes));
                Ok(content)
            }
            Self::Remove(removal) => {
                let Ok(count) = u16::try_from(removal.kept.len()) else {
                    return Err(Unreadable::CountOutOfBounds);
                };
                let mut content = removal.device.bytes().to_vec();
                content.extend(count.to_be_bytes());
                content.extend(removal.kept.iter().flat_map(StatementId::bytes));
                Ok(content)
            }
            Self::Unknown(unknown) => Ok(unknown.content.clone()),
        }
    }
}

fn content_of_a_founding(founding: &Founding) -> Result<Vec<u8>, Unreadable> {
    let kind = match founding.kind {
        GroupKind::Personal => PERSONAL,
        GroupKind::Organisation => ORGANISATION,
    };
    Ok([
        vec![kind],
        with_its_length(founding.name.as_bytes())?,
        founding.founder.to_bytes()?,
    ]
    .concat())
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Draft {
    pub group: GroupId,
    pub signer: DeviceId,
    pub signed_at: u64,
    pub number: ActNumber,
    pub body: Body,
}

impl Draft {
    fn unsigned(&self) -> Result<Vec<u8>, Unreadable> {
        let group = match self.body {
            Body::Found(_) => &GROUP_OF_A_FOUNDING,
            Body::Approve(_)
            | Body::MakeAdministrator(_)
            | Body::Renew(_)
            | Body::Remove(_)
            | Body::Unknown(_) => self.group.bytes(),
        };
        Ok([
            [self.body.kind(), u8::from(self.body.may_go_on_without_it())].as_slice(),
            group,
            self.signer.bytes(),
            &self.signed_at.to_be_bytes(),
            self.number.bytes(),
            &self.body.content()?,
        ]
        .concat())
    }

    pub fn text(&self) -> Result<Vec<u8>, Unreadable> {
        Ok(text_for(Purpose::Statement, &self.unsigned()?))
    }

    pub fn signed_with(&self, signature: &Signature) -> Result<Statement, Unreadable> {
        Statement::read(&[self.unsigned()?.as_slice(), signature.bytes()].concat())
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Statement {
    identity: StatementId,
    draft: Draft,
    unsigned: Vec<u8>,
    signature: Signature,
}

impl Statement {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        if bytes.len() > MOST_BYTES_OF_A_STATEMENT {
            return Err(Unreadable::TooLong);
        }
        let (unsigned, signature) = bytes
            .split_last_chunk::<BYTES_OF_A_SIGNATURE>()
            .ok_or(Unreadable::CutShort)?;
        let identity = digest_for(Purpose::Statement, unsigned);
        Ok(Self {
            identity: StatementId(identity),
            draft: draft_in(unsigned, GroupId(identity))?,
            unsigned: unsigned.to_vec(),
            signature: Signature::from_bytes(*signature),
        })
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        [self.unsigned.as_slice(), self.signature.bytes()].concat()
    }

    #[must_use]
    pub const fn identity(&self) -> StatementId {
        self.identity
    }

    #[must_use]
    pub const fn group(&self) -> GroupId {
        self.draft.group
    }

    #[must_use]
    pub const fn signer(&self) -> DeviceId {
        self.draft.signer
    }

    #[must_use]
    pub const fn signed_at(&self) -> u64 {
        self.draft.signed_at
    }

    #[must_use]
    pub const fn number(&self) -> ActNumber {
        self.draft.number
    }

    #[must_use]
    pub const fn body(&self) -> &Body {
        &self.draft.body
    }

    #[must_use]
    pub const fn place_in_time(&self) -> (u64, StatementId) {
        (self.draft.signed_at, self.identity)
    }

    #[must_use]
    pub fn is_signed_by(&self, approval_key: &SigningKey) -> bool {
        approval_key.signed(
            &text_for(Purpose::Statement, &self.unsigned),
            &self.signature,
        )
    }
}

fn draft_in(unsigned: &[u8], identity: GroupId) -> Result<Draft, Unreadable> {
    let (kind, rest) = byte_at_the_start(unsigned)?;
    let (may_go_on_without_it, rest) = yes_or_no_at_the_start(rest)?;
    let (named_group, rest) = array_at_the_start(rest)?;
    let (signer, rest) = array_at_the_start(rest)?;
    let (signed_at, rest) = array_at_the_start(rest)?;
    let (number, content) = array_at_the_start(rest)?;
    let signer = DeviceId::from_bytes(signer);
    let body = match kind {
        FOUND => Body::Found(founding_in(content)?),
        APPROVE => Body::Approve(approval_in(content)?),
        MAKE_ADMINISTRATOR => Body::MakeAdministrator(device_in(content)?),
        RENEW => Body::Renew(renewed_in(content)?),
        REMOVE => Body::Remove(removal_in(content)?),
        kind => Body::Unknown(UnknownKind {
            kind,
            may_go_on_without_it,
            content: content.to_vec(),
        }),
    };
    if may_go_on_without_it != body.may_go_on_without_it() {
        return Err(Unreadable::NotAValue(u8::from(may_go_on_without_it)));
    }
    let group = match &body {
        Body::Found(founding) => {
            if named_group != GROUP_OF_A_FOUNDING {
                return Err(Unreadable::LeftOver);
            }
            if founding.founder.identity() != signer {
                return Err(Unreadable::SignerIsNotTheFounder);
            }
            identity
        }
        Body::Approve(_)
        | Body::MakeAdministrator(_)
        | Body::Renew(_)
        | Body::Remove(_)
        | Body::Unknown(_) => GroupId(named_group),
    };
    Ok(Draft {
        group,
        signer,
        signed_at: u64::from_be_bytes(signed_at),
        number: ActNumber(number),
        body,
    })
}

fn founding_in(content: &[u8]) -> Result<Founding, Unreadable> {
    let (kind, rest) = byte_at_the_start(content)?;
    let kind = match kind {
        PERSONAL => GroupKind::Personal,
        ORGANISATION => GroupKind::Organisation,
        other => return Err(Unreadable::NotAValue(other)),
    };
    let (name, rest) = text_at_the_start(rest)?;
    let bounds = match kind {
        GroupKind::Personal => 0..=0,
        GroupKind::Organisation => 0..=MOST_BYTES_OF_A_NAME,
    };
    if !bounds.contains(&name.len()) {
        return Err(Unreadable::NameOutOfBounds);
    }
    let (founder, rest) = Card::at_the_start(rest)?;
    nothing_is_left(rest)?;
    Ok(Founding {
        kind,
        name,
        founder,
    })
}

fn approval_in(content: &[u8]) -> Result<Approval, Unreadable> {
    let (administrator, rest) = yes_or_no_at_the_start(content)?;
    let (card, rest) = Card::at_the_start(rest)?;
    nothing_is_left(rest)?;
    Ok(Approval {
        card,
        administrator,
    })
}

fn device_in(content: &[u8]) -> Result<DeviceId, Unreadable> {
    let (device, rest) = array_at_the_start(content)?;
    nothing_is_left(rest)?;
    Ok(DeviceId::from_bytes(device))
}

fn renewed_in(content: &[u8]) -> Result<Vec<DeviceId>, Unreadable> {
    let (count, rest) = byte_at_the_start(content)?;
    let count = usize::from(count);
    if count == 0 || count > MOST_DEVICES_OF_A_RENEWAL {
        return Err(Unreadable::CountOutOfBounds);
    }
    let devices = identities_in(rest)?;
    if devices.len() != count {
        return Err(Unreadable::CountOutOfBounds);
    }
    Ok(devices.into_iter().map(DeviceId::from_bytes).collect())
}

fn removal_in(content: &[u8]) -> Result<Removal, Unreadable> {
    let (device, rest) = array_at_the_start(content)?;
    let (count, rest) = array_at_the_start(rest)?;
    let kept = identities_in(rest)?;
    if kept.len() != usize::from(u16::from_be_bytes(count)) {
        return Err(Unreadable::CountOutOfBounds);
    }
    Ok(Removal {
        device: DeviceId::from_bytes(device),
        kept: kept.into_iter().map(StatementId).collect(),
    })
}

fn identities_in(bytes: &[u8]) -> Result<Vec<[u8; BYTES_OF_AN_IDENTITY]>, Unreadable> {
    let (identities, rest) = bytes.as_chunks::<BYTES_OF_AN_IDENTITY>();
    nothing_is_left(rest)?;
    Ok(identities.to_vec())
}

#[must_use]
pub fn statements_in(bytes: &[u8]) -> Vec<Statement> {
    let mut statements = Vec::new();
    let mut rest = bytes;
    while let Ok((statement, after)) = counted_at_the_start(rest) {
        statements.extend(Statement::read(statement));
        rest = after;
    }
    statements
}

#[must_use]
pub fn bytes_of_statements(statements: &[Statement]) -> Vec<u8> {
    packed(statements, usize::MAX).concat()
}

#[must_use]
pub fn packed(statements: &[Statement], most_bytes: usize) -> Vec<Vec<u8>> {
    let mut packs = vec![Vec::new()];
    for statement in statements {
        let Ok(bytes) = with_its_length(&statement.to_bytes()) else {
            continue;
        };
        match packs.last_mut() {
            Some(pack) if pack.is_empty() || pack.len() + bytes.len() <= most_bytes => {
                pack.extend(bytes);
            }
            Some(_) | None => packs.push(bytes),
        }
    }
    packs.retain(|pack| !pack.is_empty());
    packs
}
