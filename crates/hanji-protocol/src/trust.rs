use std::fmt;

use serde::{Deserialize, Serialize};

use crate::body::{field_at_the_start, last_bytes, nothing_is_left, read, written};
use crate::fault::{Fault, NotWritten};
use crate::frame::{framed, kind_and_body};
use crate::kind::{
    ACT, ANSWER_TO_AN_ACT, ANSWER_TO_SETTING_UP, ATTACHED, CHANGE_OF_THE_COMPUTER, CONNECT_AGAIN,
    LET_IN, LOG_OF_ACCESS, NUMBER_FOR_AN_ACT, OPEN_REMOVALS, OPEN_TO_OTHERS, OWN_KEYS, PAIRING,
    RECORD_OF_A_GROUP, RELAY, RELAY_OF_A_GROUP, REQUEST_FOR_A_NUMBER, SET_UP,
    STATEMENTS_OF_A_MEMBER, TRUST_ON_DISK,
};
use crate::parts::{MOST_BYTES_OF_A_PART, in_parts};
use crate::relay::RelayHost;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct ActNumber(pub [u8; 16]);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct DeviceIdentity(pub [u8; 32]);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct StatementIdentity(pub [u8; 32]);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PairingResult {
    Joined,
    CodeDidNotMatch,
    CodeExpired,
    KeysNotProven,
    NameNotAllowed,
    NotApproved,
    RecordNotValid,
    PairingBroken,
    OtherEndLeft,
    Cancelled,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Pairing {
    Started,
    Ended {
        device: Option<DeviceIdentity>,
        result: PairingResult,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SetUp {
    pub gives_up_its_groups: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StatementsOfAMember {
    pub member: DeviceIdentity,
    pub statements: Vec<u8>,
}

impl StatementsOfAMember {
    fn read(body: &[u8]) -> Result<Self, Fault> {
        let (member, rest) = field_at_the_start(body)?;
        Ok(Self {
            member,
            statements: last_bytes(rest)?,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ChangeOfTheComputer {
    TheNetworkChanged,
    ItWoke,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromApp {
    RequestForANumber,
    Act(Vec<u8>),
    Pairing(Pairing),
    SetUp(SetUp),
    StatementsOfAMember(StatementsOfAMember),
    ConnectAgain,
    ChangeOfTheComputer(ChangeOfTheComputer),
    Relay(Option<RelayHost>),
}

impl FromApp {
    pub fn read(message: &[u8]) -> Result<Self, Fault> {
        let (kind, body) = kind_and_body(message)?;
        match kind {
            REQUEST_FOR_A_NUMBER => {
                nothing_is_left(body)?;
                Ok(Self::RequestForANumber)
            }
            ACT => Ok(Self::Act(body.to_vec())),
            PAIRING => read(body).map(Self::Pairing),
            SET_UP => read(body).map(Self::SetUp),
            STATEMENTS_OF_A_MEMBER => {
                StatementsOfAMember::read(body).map(Self::StatementsOfAMember)
            }
            CONNECT_AGAIN => {
                nothing_is_left(body)?;
                Ok(Self::ConnectAgain)
            }
            CHANGE_OF_THE_COMPUTER => read(body).map(Self::ChangeOfTheComputer),
            RELAY => read(body).map(Self::Relay),
            other => Err(Fault::UnknownKind(other)),
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        match self {
            Self::RequestForANumber => framed(REQUEST_FOR_A_NUMBER, &[]),
            Self::Act(act) => framed(ACT, act),
            Self::Pairing(body) => written(PAIRING, body),
            Self::SetUp(body) => written(SET_UP, body),
            Self::StatementsOfAMember(body) => written(STATEMENTS_OF_A_MEMBER, body),
            Self::ConnectAgain => framed(CONNECT_AGAIN, &[]),
            Self::ChangeOfTheComputer(body) => written(CHANGE_OF_THE_COMPUTER, body),
            Self::Relay(body) => written(RELAY, body),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ActRefusal {
    NotSigned,
    NumberNotValid,
    NotAllowedToSign,
    NotAMember,
    RecordNotValid,
    AlreadyInAGroup,
    DeviceWasRemoved,
    NameNotAllowed,
    GroupIsFull,
    RecordIsFull,
    NotSaved,
}

impl fmt::Display for ActRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotSigned => "not signed",
            Self::NumberNotValid => "number not valid",
            Self::NotAllowedToSign => "not allowed to sign",
            Self::NotAMember => "not a member",
            Self::RecordNotValid => "record not valid",
            Self::AlreadyInAGroup => "already in a group",
            Self::DeviceWasRemoved => "device was removed",
            Self::NameNotAllowed => "name not allowed",
            Self::GroupIsFull => "group is full",
            Self::RecordIsFull => "record is full",
            Self::NotSaved => "not saved",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AnswerToAnAct {
    Accepted,
    AcceptedAndNotSaved,
    Refused(ActRefusal),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum GroupKind {
    Personal,
    Organisation,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RecordOfAGroup {
    pub group: GroupKind,
    pub part: Vec<u8>,
    pub more_follows: bool,
}

impl RecordOfAGroup {
    #[must_use]
    pub fn in_parts(group: GroupKind, record: &[u8]) -> Vec<Self> {
        let mut parts = Vec::new();
        let mut rest = record;
        while let Some((part, after)) = rest.split_at_checked(MOST_BYTES_OF_A_PART)
            && !after.is_empty()
        {
            parts.push(Self {
                group,
                part: part.to_vec(),
                more_follows: true,
            });
            rest = after;
        }
        parts.push(Self {
            group,
            part: rest.to_vec(),
            more_follows: false,
        });
        parts
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OpenRemoval {
    pub statement: StatementIdentity,
    pub removed: DeviceIdentity,
    pub is_at_the_relay: bool,
    pub members_that_did_not_tell: Vec<DeviceIdentity>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OpenRemovals {
    pub removals: Vec<OpenRemoval>,
    pub more_follows: bool,
}

impl OpenRemovals {
    pub fn in_parts(removals: Vec<OpenRemoval>) -> Result<Vec<Self>, NotWritten> {
        let mut parts = Vec::new();
        for removals in in_parts(removals)? {
            parts.push(Self {
                removals,
                more_follows: true,
            });
        }
        if let Some(last) = parts.last_mut() {
            last.more_follows = false;
        }
        Ok(parts)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LogOfAccess {
    Written,
    LinesAreDropped,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TrustOnDisk {
    Saved,
    NotSaved,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum OwnKeys {
    #[default]
    NotMade,
    Made(Vec<u8>),
    OfAnotherComputer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AnswerToSettingUp {
    Done,
    WouldLeaveItsGroups,
    NoSecureEnclave,
    NotMade,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StandingOfARelay {
    NotWanted,
    Connecting,
    Connected,
    NotReached,
    NotVerified,
    NotAsExpected,
    Refused(String),
    Replaced,
    Cut,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RelayOfAGroup {
    pub group: GroupKind,
    pub standing: StandingOfARelay,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ToApp {
    NumberForAnAct(ActNumber),
    AnswerToAnAct(AnswerToAnAct),
    RecordOfAGroup(RecordOfAGroup),
    LetIn(Vec<DeviceIdentity>),
    IsOpenToOthers(bool),
    Attached(Vec<DeviceIdentity>),
    OpenRemovals(OpenRemovals),
    TrustOnDisk(TrustOnDisk),
    LogOfAccess(LogOfAccess),
    OwnKeys(OwnKeys),
    AnswerToSettingUp(AnswerToSettingUp),
    RelayOfAGroup(RelayOfAGroup),
}

impl ToApp {
    pub fn read(message: &[u8]) -> Result<Self, Fault> {
        let (kind, body) = kind_and_body(message)?;
        match kind {
            NUMBER_FOR_AN_ACT => read(body).map(Self::NumberForAnAct),
            ANSWER_TO_AN_ACT => read(body).map(Self::AnswerToAnAct),
            RECORD_OF_A_GROUP => read(body).map(Self::RecordOfAGroup),
            LET_IN => read(body).map(Self::LetIn),
            OPEN_TO_OTHERS => read(body).map(Self::IsOpenToOthers),
            ATTACHED => read(body).map(Self::Attached),
            OPEN_REMOVALS => read(body).map(Self::OpenRemovals),
            TRUST_ON_DISK => read(body).map(Self::TrustOnDisk),
            LOG_OF_ACCESS => read(body).map(Self::LogOfAccess),
            OWN_KEYS => read(body).map(Self::OwnKeys),
            ANSWER_TO_SETTING_UP => read(body).map(Self::AnswerToSettingUp),
            RELAY_OF_A_GROUP => read(body).map(Self::RelayOfAGroup),
            other => Err(Fault::UnknownKind(other)),
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        match self {
            Self::NumberForAnAct(body) => written(NUMBER_FOR_AN_ACT, body),
            Self::AnswerToAnAct(body) => written(ANSWER_TO_AN_ACT, body),
            Self::RecordOfAGroup(body) => written(RECORD_OF_A_GROUP, body),
            Self::LetIn(body) => written(LET_IN, body),
            Self::IsOpenToOthers(body) => written(OPEN_TO_OTHERS, body),
            Self::Attached(body) => written(ATTACHED, body),
            Self::OpenRemovals(body) => written(OPEN_REMOVALS, body),
            Self::TrustOnDisk(body) => written(TRUST_ON_DISK, body),
            Self::LogOfAccess(body) => written(LOG_OF_ACCESS, body),
            Self::OwnKeys(body) => written(OWN_KEYS, body),
            Self::AnswerToSettingUp(body) => written(ANSWER_TO_SETTING_UP, body),
            Self::RelayOfAGroup(body) => written(RELAY_OF_A_GROUP, body),
        }
    }
}
