use hanji_protocol::trust::ActRefusal;
use hanji_trust::shown_name;

const FIRST_SYLLABLE: u32 = 0xAC00;
const LAST_SYLLABLE: u32 = 0xD7A3;
const SYLLABLES_WITH_ONE_BEGINNING_AND_VOWEL: u32 = 28;
const LETTERS_READ_WITH_A_FINAL_CONSONANT: [char; 11] =
    ['l', 'm', 'n', 'r', '0', '1', '3', '6', '7', '8', 'ㄹ'];

pub const NO_SECURE_ENCLAVE: &str = if cfg!(windows) {
    "이 컴퓨터에서 Windows Hello나 보안 칩(TPM)을 쓸 수 없어서 다른 기기와 연결할 수 없어요. Windows 설정의 로그인 옵션에서 PIN을 만든 뒤 다시 시도해 주세요"
} else {
    "이 컴퓨터에는 Secure Enclave가 없어서 다른 기기와 연결할 수 없어요"
};
pub const RELAY_IS_NOT_NAMED: &str = if cfg!(windows) {
    r"중계 서버가 정해져 있지 않아서 다른 컴퓨터와 연결할 수 없어요. %APPDATA%\hanji\hanjirc에 set relay relay.example.org처럼 중계 서버 주소를 적어 주세요"
} else {
    "중계 서버가 정해져 있지 않아서 다른 컴퓨터와 연결할 수 없어요. ~/.config/hanji/hanjirc에 set relay relay.example.org처럼 중계 서버 주소를 적어 주세요"
};
pub const HOLDER_IS_OLDER: &str = if cfg!(windows) {
    "터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. Windows에서 로그아웃했다가 다시 로그인해 주세요. 열려 있는 탭은 그때 끝나요"
} else {
    "터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. hanji를 종료하고 다시 열어 주세요"
};
pub const THE_SYSTEM_DOES_NOT_SAY_WHAT_IT_ASKS_FOR: bool = cfg!(windows);
pub const ANSWER_THE_SYSTEM: &str = "Windows의 확인 창에 답해 주세요";
pub const MAKES_ITS_KEYS: &str = "이 컴퓨터의 연결 설정 만들기";
pub const KEYS_WERE_NOT_MADE: &str = "이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요";
pub const IS_OPEN: &str = "다른 기기에서 열기가 켜져 있어요";
pub const IS_CLOSED: &str = "다른 기기에서 열기가 꺼져 있어요";
pub const CHECKS_THE_DEVICE: &str = "기기를 확인하고 있어요";
pub const NAME_IS_TAKEN: &str = "같은 이름의 기기가 이미 있어요";
pub const WAITS_FOR_THE_APPROVAL: &str = "다른 기기에서 추가를 확인하면 이어서 참여할 수 있어요";
pub const OPENS_WHILE_IT_IS_ON: &str =
    "참여하면 다른 기기에서 열기가 켜져 있는 동안 이 그룹의 기기에서 이 컴퓨터를 열 수 있어요";
pub const NOT_JOINED: &str =
    "추가했지만 아직 참여하지 않았어요. 새 코드를 만들어 그 기기에서 입력하면 마칠 수 있어요";
pub const NOT_ANSWERED: &str = "적용됐는지 확인하지 못했어요. 잠시 뒤에 다시 시도해 주세요";
pub const NOT_SAVED: &str = "적용했지만 저장하지 못했어요. 저장하기 전에 컴퓨터나 hanji가 다시 시작하면 적용이 풀려요. 디스크 공간을 확인해 주세요";
pub const ANOTHER_ACT_IS_AT_WORK: &str =
    "앞의 요청을 마치지 않았어요. 확인 창에 답한 뒤 다시 시도해 주세요";
pub const NOT_SIGNED: &str = "확인하지 못해서 적용하지 않았어요. 다시 시도해 주세요";
pub const KEYS_ARE_GONE: &str =
    "이 컴퓨터에서 만든 키를 더 쓸 수 없어서 적용하지 못했어요. 연결 설정을 새로 해 주세요";
pub const GIVE_THE_CODE: &str =
    "추가할 기기에서 이 코드를 입력해 주세요. 이 코드를 다른 사람에게 보내지 마세요";
pub const CODE_IS_WRONG: &str = "코드가 맞지 않아요. 다시 확인해 주세요";
pub const COMPARE_THE_DIGITS: &str =
    "추가할 기기에 같은 숫자가 보일 때만 추가해 주세요. 이름은 그 기기가 보낸 거예요";
pub const NOT_FINISHED: &str = "추가를 마치지 못했어요. 새 코드를 만들어 다시 입력해 주세요";
pub const REMOVED_FROM_THE_PERSONAL_GROUP: &str =
    "이 컴퓨터는 내 기기에서 제거됐어요. 다시 연결하려면 연결 설정을 새로 해 주세요";
pub const REMOVAL_IS_NOT_AT_THE_RELAY: &str =
    "다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요";
pub const CHANGE_IS_NOT_TOLD: &str = "다른 컴퓨터는 아직 이 변경을 몰라요. 연결되면 바로 알릴게요";
pub const TURNED_OFF_BY_JOINING: &str =
    "내 기기에 참여해서 다른 기기에서 열기를 껐어요. 이 컴퓨터를 열 수 있게 하려면 다시 켜 주세요";
pub const LOG_IS_NOT_WRITTEN: &str =
    "다른 기기의 접속 기록을 저장하지 못하고 있어요. 디스크 공간과 폴더 권한을 확인해 주세요";
pub const FILE_OF_ANOTHER_COMPUTER: &str = "다른 컴퓨터의 파일이라 열 수 없어요";
pub const INPUT_MAY_BE_LOST: &str = "마지막에 입력한 내용이 전달되지 않았을 수 있어요";
pub const INPUT_WAS_DROPPED: &str =
    "연결이 끊긴 동안 입력한 내용은 전달되지 않았어요. 화면을 확인하고 다시 입력해 주세요";
pub const NEWER_VERSION_IS_NEEDED: &str = "hanji의 새 버전이 필요해요. hanji를 업데이트해 주세요";
pub const LET_IT_OPEN: &str = "이 컴퓨터 열게 하기";
pub const REMOVED_EVERYWHERE: &str = "모든 컴퓨터에서 이 기기를 제거했어요";

#[must_use]
pub const fn why_an_act_was_refused(refusal: ActRefusal) -> &'static str {
    match refusal {
        ActRefusal::NotSigned => {
            "이 컴퓨터에서 확인한 요청이 아니라서 적용하지 못했어요. 다시 시도해 주세요"
        }
        ActRefusal::NumberNotValid => {
            "확인이 만료돼서 적용하지 못했어요. 다시 시도하고 1분 안에 확인해 주세요"
        }
        ActRefusal::NotAllowedToSign => "조직의 관리자만 할 수 있어요. 관리자에게 요청해 주세요",
        ActRefusal::NotAMember => {
            "이 그룹에 없는 기기라서 적용하지 못했어요. 기기 목록을 다시 확인해 주세요"
        }
        ActRefusal::RecordNotValid => {
            "받은 그룹 정보가 맞지 않아서 참여하지 못했어요. 새 코드로 다시 시도해 주세요"
        }
        ActRefusal::AlreadyInAGroup => {
            "이미 다른 그룹에 참여한 컴퓨터예요. 그룹을 바꾸려면 이 컴퓨터의 연결 설정을 새로 해 주세요"
        }
        ActRefusal::DeviceWasRemoved => {
            "그룹에서 제거한 기기예요. 그 기기에서 연결 설정을 새로 하면 다시 추가할 수 있어요"
        }
        ActRefusal::NameNotAllowed => "이름은 1자부터 64자까지 쓸 수 있어요. 이름을 바꿔 주세요",
        ActRefusal::GroupIsFull => {
            "한 그룹에는 기기를 64대까지 추가할 수 있어요. 쓰지 않는 기기를 제거해 주세요"
        }
        ActRefusal::RecordIsFull => "이 그룹에는 더 추가할 수 없어요. 새 그룹을 만들어 주세요",
        ActRefusal::NotSaved => {
            "저장하지 못해서 적용하지 못했어요. 디스크 공간을 확인하고 다시 시도해 주세요"
        }
    }
}

#[must_use]
pub fn digits_of_this_computer(digits: &str) -> String {
    format!("이 컴퓨터의 숫자: {digits}")
}

#[must_use]
pub fn holds_until(time: &str) -> String {
    format!("{time}까지 쓸 수 있어요")
}

#[must_use]
pub fn codes_are_stopped_until(time: &str) -> String {
    format!("코드가 세 번 맞지 않았어요. {time}부터 새 코드를 만들 수 있어요")
}

#[must_use]
pub fn waits_for_the_joining_at(name: &str) -> String {
    format!("{name}에서 참여를 확인하면 끝나요")
}

#[must_use]
pub fn opens_every_own_computer(name: &str) -> String {
    format!("{name}에서 내 기기 중 다른 기기에서 열기가 켜져 있는 모든 컴퓨터를 열 수 있어요")
}

#[must_use]
pub fn spoken_name(name: &str) -> String {
    shown_name(name)
}

fn ends_with_a_consonant(name: &str) -> bool {
    let last = name.chars().rev().find(|letter| letter.is_alphanumeric());
    last.is_some_and(|letter| {
        let number = u32::from(letter);
        if (FIRST_SYLLABLE..=LAST_SYLLABLE).contains(&number) {
            !(number - FIRST_SYLLABLE).is_multiple_of(SYLLABLES_WITH_ONE_BEGINNING_AND_VOWEL)
        } else {
            LETTERS_READ_WITH_A_FINAL_CONSONANT.contains(&letter.to_ascii_lowercase())
        }
    })
}

#[must_use]
pub fn or_and_with(name: &str, (after_a_consonant, after_a_vowel): (&str, &str)) -> String {
    let particle = if ends_with_a_consonant(name) {
        after_a_consonant
    } else {
        after_a_vowel
    };
    format!("{name}{particle}")
}

#[must_use]
pub fn joined_with_and(name: &str) -> String {
    or_and_with(name, ("과", "와"))
}

#[must_use]
pub fn as_the_object(name: &str) -> String {
    or_and_with(name, ("을", "를"))
}

#[must_use]
pub fn as_the_topic(name: &str) -> String {
    or_and_with(name, ("은", "는"))
}
