pub const ASKED_BY_A_COMMAND: &str = "hanji 명령이 요청했어요";
pub const MAKES_ITS_KEYS_FOR_A_COMMAND: &str =
    "이 컴퓨터의 연결 설정 만들기. hanji 명령이 요청했어요";
pub const NOT_CONFIRMED: &str = "확인하지 않아서 그만뒀어요";
pub const SOMETHING_GOES_ON: &str =
    "hanji가 다른 요청을 처리하고 있어요. 끝난 뒤 다시 실행해 주세요";
pub const TAKEN_OVER: &str =
    "hanji 창에서 기기 추가나 코드 입력을 새로 시작해서 그만뒀어요. 끝난 뒤 다시 실행해 주세요";
pub const TRUST_IS_NOT_KNOWN: &str =
    "이 컴퓨터의 터미널과 연결되지 않아서 실행하지 못했어요. 잠시 뒤에 다시 실행해 주세요";
pub const NO_OWN_GROUP: &str = "내 기기가 아직 없어요. hanji device create-group으로 만들어 주세요";
pub const IN_NO_GROUP: &str = "이 컴퓨터는 그룹에 없어요. hanji device create-group으로 내 기기를 만들거나 hanji device join으로 참여할 수 있어요";
pub const CLOSED_WITHOUT_A_GROUP: &str = "이 컴퓨터가 그룹에 없어서 다른 기기에서 열기를 켜지 않았어요. 먼저 hanji device create-group으로 내 기기를 만들거나 hanji device join으로 참여해 주세요";
pub const FOUNDED_ALREADY: &str =
    "이 컴퓨터는 이미 내 기기에 있어요. 새로 만들려면 먼저 hanji device reset을 실행해 주세요";
pub const JOINED_ALREADY: &str = "이 컴퓨터는 이미 내 기기에 있어요. 다른 그룹에 참여하려면 먼저 hanji device reset을 실행하고, 조직의 코드면 hanji device join --organization을 실행해 주세요";
pub const KEYS_TO_BE_RESET: &str = "이 컴퓨터에 맞는 연결 설정이 없어요. hanji device reset --lose-groups로 새로 한 뒤 다시 실행해 주세요";
pub const TURNED_ON: &str = "다른 기기에서 열기를 켰어요";
pub const TURNED_OFF: &str = "다른 기기에서 열기를 껐어요";
pub const LEFT_AS_IT_WAS: &str = "조직에 참여해서 다른 기기에서 열기는 켜지 않고 그대로 뒀어요";
pub const ANSWER_AT_THE_COMPUTER: &str = "이 컴퓨터의 화면에서 확인해 주세요";
pub const OPENS_FOR_THE_GROUP: &str =
    "참여하면 이 그룹의 기기에서 이 컴퓨터를 열 수 있게 다른 기기에서 열기도 켜요";
pub const SET_UP_ANEW: &str = "연결 설정을 새로 만들었어요";
pub const RESET_WITHOUT_A_GROUP: &str = "이 컴퓨터는 그룹에 없어요. 연결 설정을 새로 하려면 hanji device reset --lose-groups를 실행해 주세요";

#[must_use]
pub fn asked_by_a_command(question: &str) -> String {
    format!("{question}. {ASKED_BY_A_COMMAND}")
}

#[must_use]
pub fn rests_until(time: &str) -> String {
    format!(
        "바로 앞의 확인에 답하지 않았어요. {time}부터 다시 실행할 수 있어요. hanji 창에서 컴퓨터 선택을 열면 바로 실행할 수 있어요"
    )
}

#[must_use]
pub fn was_removed_from(group: &str) -> String {
    format!(
        "이 컴퓨터는 {group}에서 제거됐어요. hanji device reset --lose-groups로 연결 설정을 새로 한 뒤 다시 실행해 주세요"
    )
}

#[must_use]
pub fn is_in_already(group: &str) -> String {
    format!(
        "이 컴퓨터는 이미 {group}에 있어요. 다른 조직에 참여하려면 먼저 hanji device reset을 실행해 주세요"
    )
}

#[must_use]
pub fn reset_needs_its_option(groups: &str) -> String {
    format!(
        "연결 설정을 새로 하면 이 컴퓨터가 {groups}에서 빠져요. 계속하려면 hanji device reset --lose-groups를 실행해 주세요"
    )
}

#[must_use]
pub fn leaves(groups: &str) -> String {
    format!("연결 설정을 새로 해서 {groups}에서 빠져요")
}

#[must_use]
pub fn command_that_joins(code: &str) -> String {
    format!("hanji device join {code}")
}
