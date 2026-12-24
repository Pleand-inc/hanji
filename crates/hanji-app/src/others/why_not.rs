use hanji_channel::{AttemptEnd, EndReason, VERSION};
use hanji_holder::carrier::{Cut, Refusal};
use hanji_protocol::closing::Reason;
use hanji_protocol::trust::StandingOfARelay;

use crate::others::texts::{as_the_object, joined_with_and, spoken_name};
use crate::without_a_holder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WhyNot {
    NotConnected,
    OtherEndNotProven,
    ThisVersionIsOlder,
    TheOtherVersionIsOlder,
    NotLetIn,
    NotAMember,
    TurnedOff,
    TakenOffTheList,
    EndedAtTheComputer,
    NewerVersionNeeded,
    TooManyViewers,
    RelayNotNamed,
    RelayNotReached,
    RelayNotVerified,
    RelayNotAsExpected,
    RelayRefused(Refusal),
    OpenedOnceMore,
    NoOwnKeys,
}

impl WhyNot {
    #[must_use]
    pub const fn of_an_attempt(end: AttemptEnd) -> Self {
        match end {
            AttemptEnd::NotAnswered | AttemptEnd::TooManyOpenings => Self::NotConnected,
            AttemptEnd::OtherEndNotProven => Self::OtherEndNotProven,
            AttemptEnd::VersionNotSupported {
                version_of_the_holder,
            } => {
                if version_of_the_holder > VERSION {
                    Self::ThisVersionIsOlder
                } else {
                    Self::TheOtherVersionIsOlder
                }
            }
            AttemptEnd::NotLetIn => Self::NotLetIn,
            AttemptEnd::NotAMember => Self::NotAMember,
        }
    }

    #[must_use]
    pub const fn of_an_end(reason: EndReason) -> Option<Self> {
        match reason {
            EndReason::TurnedOff => Some(Self::TurnedOff),
            EndReason::TakenOffTheList => Some(Self::TakenOffTheList),
            EndReason::NotAMember => Some(Self::NotAMember),
            EndReason::EndedAtTheComputer => Some(Self::EndedAtTheComputer),
            EndReason::NewerVersionNeeded => Some(Self::NewerVersionNeeded),
            EndReason::WindowLeft
            | EndReason::Age
            | EndReason::HandedOver
            | EndReason::FrameNotAuthentic
            | EndReason::FrameTooLarge => None,
        }
    }

    #[must_use]
    pub const fn of_a_cut_of_the_relay(cut: &Cut) -> Self {
        match cut {
            Cut::NotVerified(_) => Self::RelayNotVerified,
            Cut::NotAsExpected(_) => Self::RelayNotAsExpected,
            Cut::Refused(refusal) => Self::RelayRefused(*refusal),
            Cut::Replaced => Self::OpenedOnceMore,
            Cut::NotStarted(_)
            | Cut::NameNotFound(_)
            | Cut::NotReached(_)
            | Cut::NotAnswered
            | Cut::Closed(_)
            | Cut::Broken(_)
            | Cut::Silent
            | Cut::Slept => Self::RelayNotReached,
        }
    }

    #[must_use]
    pub const fn of_the_holder(reason: &Reason) -> Option<Self> {
        match reason {
            Reason::VersionNotCommon(_) => Some(Self::TheOtherVersionIsOlder),
            Reason::TooManyViewers => Some(Self::TooManyViewers),
            Reason::MessageSize
            | Reason::MessageMalformed
            | Reason::TooManyRequests
            | Reason::ViewerSilent
            | Reason::OnlyOnThisComputer
            | Reason::HandedOver
            | Reason::NewVersionMissing
            | Reason::StateNotRead
            | Reason::TrialFailed
            | Reason::StateNotWritten
            | Reason::HandoverTimedOut
            | Reason::Busy
            | Reason::NoMemory
            | Reason::OfALaterVersion(_) => None,
        }
    }

    #[must_use]
    pub const fn stands_in_the_place_of_the_time(self) -> bool {
        match self {
            Self::NotConnected | Self::RelayNotReached => false,
            Self::OtherEndNotProven
            | Self::ThisVersionIsOlder
            | Self::TheOtherVersionIsOlder
            | Self::NotLetIn
            | Self::NotAMember
            | Self::TurnedOff
            | Self::TakenOffTheList
            | Self::EndedAtTheComputer
            | Self::NewerVersionNeeded
            | Self::TooManyViewers
            | Self::RelayNotNamed
            | Self::RelayNotVerified
            | Self::RelayNotAsExpected
            | Self::RelayRefused(_)
            | Self::OpenedOnceMore
            | Self::NoOwnKeys => true,
        }
    }

    #[must_use]
    pub fn text(self, name: &str) -> String {
        let name = spoken_name(name);
        match self {
            Self::NotConnected => format!(
                "{name}에 연결할 수 없어요. 컴퓨터가 켜져 있고 로그인되어 있는지, 잠자기 상태가 아닌지, 다른 기기에서 열기가 켜져 있는지 확인해 주세요"
            ),
            Self::OtherEndNotProven => {
                format!("응답한 컴퓨터가 {name}인지 확인할 수 없어서 연결하지 않았어요")
            }
            Self::ThisVersionIsOlder => format!(
                "이 컴퓨터의 hanji가 오래돼서 {name}에 연결할 수 없어요. 이 컴퓨터의 hanji를 업데이트해 주세요"
            ),
            Self::TheOtherVersionIsOlder => format!(
                "{name}의 hanji가 오래돼서 연결할 수 없어요. {name}의 hanji를 업데이트해 주세요"
            ),
            Self::NotLetIn => format!(
                "{object} 열 수 있는 기기 목록에 이 컴퓨터가 없어요. {object} 쓰는 사람이 이 컴퓨터를 추가할 수 있어요",
                object = as_the_object(&name)
            ),
            Self::NotAMember => format!(
                "{name}의 그룹에 이 컴퓨터가 없어서 연결할 수 없어요. 그룹의 기기 목록을 확인해 주세요"
            ),
            Self::TurnedOff => format!(
                "{name}에서 다른 기기에서 열기를 껐어요. 그 컴퓨터에서 다시 켜면 열 수 있어요"
            ),
            Self::TakenOffTheList => format!(
                "{name}에서 이 컴퓨터를 열 수 있는 기기 목록에서 뺐어요. 다시 열려면 {} 쓰는 사람에게 요청해 주세요",
                as_the_object(&name)
            ),
            Self::EndedAtTheComputer => format!(
                "{name}에서 이 컴퓨터의 연결을 끊었어요. 다시 열려면 컴퓨터 선택에서 골라 주세요"
            ),
            Self::NewerVersionNeeded => {
                "hanji의 새 버전이 필요해요. hanji를 업데이트해 주세요".to_owned()
            }
            Self::TooManyViewers => without_a_holder::Reason::TooManyViewers.text().to_owned(),
            Self::RelayNotNamed => {
                "이 hanji에는 중계 서버가 정해져 있지 않아서 다른 컴퓨터를 열 수 없어요. 중계 서버가 정해진 hanji를 설치해 주세요".to_owned()
            }
            Self::RelayNotReached => {
                "중계 서버가 응답하지 않아요. 인터넷 연결을 확인하고 다시 시도해 주세요".to_owned()
            }
            Self::RelayNotVerified => {
                "중계 서버를 확인할 수 없어서 연결하지 않았어요. 네트워크를 바꾸거나 잠시 뒤에 다시 시도해 주세요".to_owned()
            }
            Self::RelayNotAsExpected => {
                "중계 서버가 예상과 다르게 응답했어요. 잠시 뒤에 다시 시도해 주세요".to_owned()
            }
            Self::RelayRefused(refusal) => text_of_a_refusal(refusal).to_owned(),
            Self::OpenedOnceMore => {
                "이 컴퓨터에서 hanji가 한 번 더 열려서 여기의 연결이 끊겼어요. 여기서 다시 열려면 컴퓨터 선택에서 골라 주세요".to_owned()
            }
            Self::NoOwnKeys => {
                "이 컴퓨터의 연결 설정을 읽지 못했어요. 연결 설정을 새로 해 주세요".to_owned()
            }
        }
    }
}

#[must_use]
pub fn of_a_standing(standing: &StandingOfARelay) -> Option<WhyNot> {
    match standing {
        StandingOfARelay::NotWanted
        | StandingOfARelay::Connecting
        | StandingOfARelay::Connected
        | StandingOfARelay::Replaced
        | StandingOfARelay::Cut => None,
        StandingOfARelay::NotReached => Some(WhyNot::RelayNotReached),
        StandingOfARelay::NotVerified => Some(WhyNot::RelayNotVerified),
        StandingOfARelay::NotAsExpected => Some(WhyNot::RelayNotAsExpected),
        StandingOfARelay::Refused(words) => Refusal::ALL
            .into_iter()
            .find(|refusal| refusal.words() == words)
            .map(WhyNot::RelayRefused),
    }
}

const fn text_of_a_refusal(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::GroupNotAdmitted => {
            "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요"
        }
        Refusal::NotProven => {
            "중계 서버가 이 컴퓨터를 확인하지 못했어요. 잠시 뒤에 다시 시도해 주세요"
        }
        Refusal::NotAMember => {
            "중계 서버가 이 컴퓨터를 그룹의 기기로 알지 못해요. 그룹의 기기 목록을 확인해 주세요"
        }
        Refusal::TooManyAttempts => {
            "중계 서버에 너무 자주 연결했어요. 잠시 뒤에 다시 시도해 주세요"
        }
        Refusal::NoSuchCode
        | Refusal::RoomInUse
        | Refusal::OtherEndLeft
        | Refusal::CodeExpired
        | Refusal::PairingBroken => {
            "이 코드는 더 쓸 수 없어요. 새 코드를 만들어 다시 입력해 주세요"
        }
        Refusal::FrameTooLarge
        | Refusal::TooManyFrames
        | Refusal::FrameNotValid
        | Refusal::RequestNotValid => "중계 서버가 연결을 끊었어요. 잠시 뒤에 다시 시도해 주세요",
    }
}

#[must_use]
pub fn text_since(name: &str, milliseconds: u64) -> String {
    let when = match milliseconds / 60_000 {
        0 => "방금".to_owned(),
        minutes @ 1..60 => format!("{minutes}분 전에"),
        minutes => format!("{}시간 전에", minutes / 60),
    };
    format!(
        "{} {when} 연결이 끊겼어요. 다시 연결하고 있어요",
        joined_with_and(&spoken_name(name))
    )
}
