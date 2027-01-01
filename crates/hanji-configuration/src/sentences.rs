use hanji_lisp::{Failure, Kind, Place};
use hanji_protocol::answer::{Refusal, WouldStop};

use crate::expression::FILE_OF_AN_EXPRESSION;
use crate::lines::left_out::LeftOut;
use crate::moments::Moment;
use crate::request::{FolderSource, NotKept};

pub const DISCONNECTED: &str = "disconnected";
const NEEDS_CONFIRMATION: &str = "needs-confirmation";
pub const OTHER_COMPUTER: &str = "other-computer";
pub const QUICK_TERMINAL: &str = "quick-terminal";
pub const NO_PERSON: &str = "no-person";
pub const PERSON_BUSY: &str = "person-busy";
pub const NOT_IN_THE_QUICK_TERMINAL: &str =
    "빠른 터미널에서는 할 수 없어요. 탭이 있는 창에서 해 주세요";
const THE_HOME_FOLDER_IS_MISSING: &str =
    "홈 폴더를 열 수 없어요. 폴더가 있는지 확인하고 다시 시도해 주세요";
const REFUSED: &str = "명령이 거절됐어요";
const FOLDERS_ARE_OF_THIS_COMPUTER: &str =
    "다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요";
const THE_CONFIGURATION_IS_ON_THIS_COMPUTER: &str =
    "설정은 이 컴퓨터에 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요";
const THE_SETTINGS_WERE_NOT_SAVED: &str =
    "설정을 저장하지 못했어요. 디스크의 빈 공간과 폴더의 권한을 확인해 주세요";
const THE_FILE_OF_THE_SETTINGS_WAS_NOT_READ: &str =
    "settings.scm을 읽지 못해서 저장하지 못했어요. 파일을 지우고 다시 시도해 주세요";
const ONLY_BY_A_PERSON: &str = "사람이 누른 명령에서만 할 수 있어요";
const A_LINE_STANDS_IN_THE_DRAWER: &str = "서랍에 치던 줄이 있어서 글을 보내지 않았어요";
const THE_TAB_STAYS_AS_ITS_PROGRAMS_RUN: &str = "실행 중인 작업이 있어서 탭을 닫지 않았어요";
pub const TOO_MANY_WAIT: &str = "앞의 명령이 끝나지 않았어요. 잠시 뒤에 다시 눌러 주세요";
pub const ONE_EXPRESSION_AT_A_TIME: &str = "식은 하나만 돌릴 수 있어요";
pub const ONLY_IN_A_FILE: &str = "파일에서만 쓸 수 있어요. init.scm에 적어 주세요";
pub const GONE_AFTER_A_RELOAD: &str = "설정이 바뀌어서 명령을 실행하지 못했어요";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failed {
    AtTheStartWithTheCopy,
    AtTheStartWithTheDefault,
    AtAReload,
    PartOfTheUser,
    PartOfTheDefault,
    Command,
}

impl Failed {
    #[must_use]
    pub fn sentence(self) -> &'static str {
        match self {
            Self::AtTheStartWithTheCopy => {
                "설정을 적용하지 못했어요. 마지막으로 적용된 설정을 써요"
            }
            Self::AtTheStartWithTheDefault => "설정을 적용하지 못했어요. 기본 설정을 써요",
            Self::AtAReload => "설정을 적용하지 못했어요. 앞의 설정을 그대로 써요",
            Self::PartOfTheUser => {
                "화면의 한 부분을 그리지 못했어요. 그 부분은 기본 모양으로 보여요"
            }
            Self::PartOfTheDefault => "화면의 한 부분을 그리지 못했어요. 그 부분은 비어 있어요",
            Self::Command => "명령을 끝내지 못했어요",
        }
    }

    #[must_use]
    pub fn because_of(self, failure: &Failure) -> String {
        format!("{}. {}", self.sentence(), places_and_words_of(failure))
    }
}

#[must_use]
pub fn on_a_failed_function(moment: Moment, failure: &Failure) -> String {
    let what_is_wrong = places_and_words_of(failure);
    format!("{} 함수를 끝내지 못했어요. {what_is_wrong}", moment.word())
}

#[must_use]
pub fn told_by_a_function(moment: Moment, text: &str) -> String {
    format!("{} 함수: {text}", moment.word())
}

const fn words_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Read => "쓰는 법에 맞지 않아요",
        Kind::File => "파일을 읽지 못했어요",
        Kind::UnknownName => "모르는 이름이에요",
        Kind::NotYetDefined => "아직 정의하지 않은 이름이에요",
        Kind::Duplicate => "같은 이름을 두 번 정했어요",
        Kind::Arguments => "값의 개수가 맞지 않아요",
        Kind::Type => "값의 종류가 맞지 않아요",
        Kind::Value => "쓸 수 없는 값이에요",
        Kind::Number => "계산할 수 없는 수예요",
        Kind::NotAllowedHere => "여기에서는 쓸 수 없어요",
        Kind::Raised => "설정이 스스로 멈췄어요",
        Kind::LimitSteps => "계산이 너무 길어요",
        Kind::LimitDepth => "너무 깊이 겹쳤어요",
        Kind::LimitMemory => "메모리를 너무 많이 썼어요",
        Kind::LimitWaiting => "답을 너무 오래 기다렸어요",
        Kind::Internal => "hanji 안에서 문제가 생겼어요",
    }
}

fn places_and_words_of(failure: &Failure) -> String {
    let first = failure.first_set_at.iter();
    let places: Vec<String> = first.chain([&failure.place]).map(place_in_words).collect();
    format!("{} {}", places.join(", "), words_of(failure.kind))
}

#[must_use]
pub fn on_what_is_wrong(failure: &Failure) -> String {
    let words = words_of(failure.kind);
    if failure.kind != Kind::UnknownName {
        return words.to_owned();
    }
    let name = failure.found.trim_matches('`');
    format!("{words}: {name}")
}

#[must_use]
pub fn of_the_nearest(name: &str) -> String {
    format!("비슷한 이름: {name}")
}

#[must_use]
pub fn place_in_words(place: &Place) -> String {
    if place.file == FILE_OF_AN_EXPRESSION {
        format!("{}번째 글자", place.column)
    } else {
        place.to_string()
    }
}

#[must_use]
pub fn of_a_refusal_without_a_notice(reason: &str) -> String {
    format!("{REFUSED}: {reason}")
}

#[must_use]
pub fn of_the_lines_left_out(count: usize, first: &LeftOut) -> String {
    let nearest = first.nearest.as_ref();
    let nearest = nearest.map(|name| format!(". {}", of_the_nearest(name)));
    format!(
        "설정의 {count}줄을 빼고 적용했어요. {}{}",
        places_and_words_of(&first.failure),
        nearest.unwrap_or_default()
    )
}

#[must_use]
pub fn of_keys_of_other_programs(keys: &[String]) -> String {
    format!(
        "다른 프로그램이 이 키를 쓰고 있어요. 다른 키로 바꿔 주세요: {}",
        keys.join(", ")
    )
}

#[cfg(not(windows))]
const WHAT_TO_DO_WITH_KEYS_WITHOUT_USE: &str =
    "맥에서는 이 키를 시스템 설정의 키보드 단축키 → 서비스에서 정해 주세요";
#[cfg(windows)]
const WHAT_TO_DO_WITH_KEYS_WITHOUT_USE: &str =
    "이 키로는 빠른 터미널을 열 수 없어요. 다른 키로 바꿔 주세요";

#[must_use]
pub fn of_keys_without_use(keys: &[String]) -> String {
    format!("{WHAT_TO_DO_WITH_KEYS_WITHOUT_USE}: {}", keys.join(", "))
}

#[must_use]
pub fn stopped_by_another_computer(command: &str) -> String {
    format!("창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: {command}")
}

#[must_use]
pub fn question_before_closing(stops: WouldStop) -> &'static str {
    match stops {
        WouldStop::TheAgent => "탭을 닫을까요? 에이전트의 작업이 중단되고, 되돌릴 수 없어요",
        WouldStop::TheCommandInTheDrawer => {
            "탭을 닫을까요? 서랍에서 실행 중인 명령이 중단되고, 되돌릴 수 없어요"
        }
        WouldStop::Both => {
            "탭을 닫을까요? 에이전트의 작업과 서랍에서 실행 중인 명령이 중단되고, 되돌릴 수 없어요"
        }
    }
}

#[must_use]
pub fn of_a_refusal(reason: &str) -> Option<String> {
    if [NEEDS_CONFIRMATION, DISCONNECTED].contains(&reason) {
        None
    } else {
        Some(format!("{REFUSED}: {reason}"))
    }
}

#[must_use]
pub fn of_a_refused_call(operation: &str, reason: &str) -> Option<String> {
    match operation {
        _ if reason == QUICK_TERMINAL => Some(NOT_IN_THE_QUICK_TERMINAL.to_owned()),
        _ if reason == NO_PERSON => Some(format!("{ONLY_BY_A_PERSON}: {operation}")),
        "send-text" if reason == PERSON_BUSY => Some(A_LINE_STANDS_IN_THE_DRAWER.to_owned()),
        _ if reason == PERSON_BUSY => None,
        "used-folders" | "choose-folder" if reason == OTHER_COMPUTER => {
            Some(FOLDERS_ARE_OF_THIS_COMPUTER.to_owned())
        }
        "open-tab-in-configuration" if reason == OTHER_COMPUTER => {
            Some(THE_CONFIGURATION_IS_ON_THIS_COMPUTER.to_owned())
        }
        _ => of_a_refusal(reason),
    }
}

#[must_use]
pub fn of_a_closing_without_a_person(refusal: &Refusal) -> Option<String> {
    matches!(refusal, Refusal::NeedsConfirmation(_))
        .then(|| THE_TAB_STAYS_AS_ITS_PROGRAMS_RUN.to_owned())
}

#[must_use]
pub fn of_what_was_not_kept(not_kept: NotKept) -> String {
    match not_kept {
        NotKept::NotSaved(_) => THE_SETTINGS_WERE_NOT_SAVED,
        NotKept::NotRead => THE_FILE_OF_THE_SETTINGS_WAS_NOT_READ,
    }
    .to_owned()
}

fn of_a_start(refusal: &Refusal) -> Option<&'static str> {
    match refusal {
        Refusal::NoTerminal => {
            Some("새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 다시 시도해 주세요")
        }
        Refusal::NoMemory => {
            Some("메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 다시 시도해 주세요")
        }
        Refusal::ShellNotStarted => {
            Some("셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인해 주세요")
        }
        Refusal::StartTimedOut => {
            Some("10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인해 주세요")
        }
        Refusal::TerminalUnknown
        | Refusal::AlreadyRunning
        | Refusal::TooManyShown
        | Refusal::SizeRefused
        | Refusal::CountRefused
        | Refusal::HistoryChanged(_)
        | Refusal::FolderMissing { .. }
        | Refusal::CommandMissing { .. }
        | Refusal::NeedsConfirmation(_)
        | Refusal::NoSuchTab
        | Refusal::NoSuchPlace
        | Refusal::NameTooLong
        | Refusal::TooManyTabs
        | Refusal::SessionRefused
        | Refusal::TellRefused
        | Refusal::TextTooLong
        | Refusal::TextEmpty
        | Refusal::SessionUnknown
        | Refusal::NotRunning
        | Refusal::StatusMissing
        | Refusal::AgentBlocked
        | Refusal::PasteNotMarked
        | Refusal::InputFull => None,
    }
}

#[must_use]
pub fn of_a_new_tab(refusal: &Refusal, source: FolderSource) -> Option<String> {
    if let Refusal::FolderMissing { folder } = refusal {
        let what_to_do = match source {
            FolderSource::TheConfiguration => "설정에서 시작 폴더를 바꿔 주세요",
            FolderSource::TheCall => "다른 폴더를 골라 주세요",
        };
        Some(format!("폴더를 열 수 없어요: {folder}. {what_to_do}"))
    } else if let Refusal::CommandMissing { program } = refusal {
        Some(format!(
            "명령을 찾지 못했어요: {program}. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요"
        ))
    } else if *refusal == Refusal::TooManyTabs {
        Some("탭은 64개까지 열 수 있어요. 탭을 닫고 다시 시도해 주세요".to_owned())
    } else {
        of_a_start(refusal).map(str::to_owned)
    }
}

#[must_use]
pub fn of_the_quick_shell(refusal: &Refusal) -> Option<&'static str> {
    if let Refusal::FolderMissing { .. } = refusal {
        Some(THE_HOME_FOLDER_IS_MISSING)
    } else {
        of_a_start(refusal)
    }
}

#[must_use]
pub fn of_a_drawer(refusal: &Refusal) -> Option<String> {
    if let Refusal::FolderMissing { folder } = refusal {
        Some(format!(
            "서랍을 열지 못했어요. 폴더를 열 수 없어요: {folder}"
        ))
    } else {
        of_a_start(refusal).map(str::to_owned)
    }
}
