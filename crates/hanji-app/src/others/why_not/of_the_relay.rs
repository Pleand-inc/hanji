use hanji_holder::carrier::{Cut, Refusal};
use hanji_protocol::trust::StandingOfARelay;

use crate::others::why_not::WhyNot;

impl WhyNot {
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

pub(super) const fn text_of_a_refusal(refusal: Refusal) -> &'static str {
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
