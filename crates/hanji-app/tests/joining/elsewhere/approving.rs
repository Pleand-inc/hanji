#![cfg(test)]

use std::time::Duration;

use hanji_app::others::time_of_day::time_of_day;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::trust::PairingResult;

use super::clocks_of_a_test::seconds;
use super::device::Device;
use super::pairing::{NewDevice, asks_whether_to_add, is_shown_as_not_joined, results, shown_code};
use super::relay_of_a_test::DIGITS_OF_THE_ROOM;
use super::trusting::founds_an_organisation_with_a_colleague;
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};

const MAKES_A_CODE: &str = "코드를 만들고 있어요";
const RELAY_DID_NOT_ANSWER: &str =
    "중계 서버가 응답하지 않아서 코드를 만들지 못했어요. 다시 시도해 주세요";
const NAME_IS_TAKEN: &str = "같은 이름의 기기가 이미 있어요";
const OPENS_EVERY_COMPUTER: &str =
    "집 맥북에서 내 기기 중 다른 기기에서 열기가 켜져 있는 모든 컴퓨터를 열 수 있어요";
const SECONDS_OF_A_CODE: u64 = 300;
const SHORT_OF_TEN_SECONDS: Duration = Duration::from_secs(8);
const PAST_TEN_SECONDS: Duration = Duration::from_secs(3);
const LONGER_THAN_THE_APP_WAITS_WITH_ITS_NEXT_ATTEMPT: Duration = Duration::from_secs(40);
const JUST_BEFORE_A_CODE_ENDS: Duration = Duration::from_secs(280);
const PAST_THE_END_OF_THE_CODE: Duration = Duration::from_secs(20);

pub(super) fn holds(bytes: &[u8], searched: &[u8]) -> bool {
    bytes
        .windows(searched.len())
        .any(|window| window == searched)
}

fn record_of_the_own_devices(others: &WorldWithOthers) -> Vec<u8> {
    others.trust.personal.as_ref().unwrap().to_bytes()
}

fn shows_a_code(others: &mut WorldWithOthers) -> bool {
    let labels = others.panel();
    labels
        .iter()
        .any(|label| label.starts_with(DIGITS_OF_THE_ROOM))
}

fn enters_under_the_name(others: &mut WorldWithOthers, (name, shown): (&str, &str)) -> NewDevice {
    others.open_the_list();
    let code = shown_code(others);
    let mut new = NewDevice::enters_as(others, (&code, Device::named(name, 70)));
    new.goes_on_until(others, |_, others| others.panel_shows(shown));
    new
}

#[test]
fn a_code_has_three_parts_of_four_digits_and_the_time_of_day_until_which_it_holds() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.open_the_list();
    let shown_from = seconds();
    let code = shown_code(&mut others);
    let shown_until = seconds();
    let shown = code.shown();
    let parts: Vec<&str> = shown.split(' ').collect();
    assert_eq!(parts.len(), 3, "{parts:?}");
    for part in parts {
        assert_eq!(part.len(), 4, "{part}");
        assert!(part.chars().all(|digit| digit.is_ascii_digit()), "{part}");
    }
    let labels = others.panel();
    let is_told = (shown_from - 1..=shown_until)
        .map(|second| {
            let until = time_of_day(second + SECONDS_OF_A_CODE);
            format!("{until}까지 쓸 수 있어요")
        })
        .any(|text| labels.contains(&text));
    assert!(is_told, "{labels:?}");
}

#[test]
fn no_code_is_shown_when_the_relay_does_not_answer_for_ten_seconds() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.relay.is_away = true;
    others.open_the_list();
    others.press("기기 추가");
    others.time_passes(SHORT_OF_TEN_SECONDS);
    assert!(others.panel_shows(MAKES_A_CODE));
    assert!(!others.panel_shows(RELAY_DID_NOT_ANSWER));
    others.time_passes(PAST_TEN_SECONDS);
    assert!(others.panel_shows(RELAY_DID_NOT_ANSWER));
    assert!(!shows_a_code(&mut others));

    others.relay.is_away = false;
    others.time_passes(LONGER_THAN_THE_APP_WAITS_WITH_ITS_NEXT_ATTEMPT);
    others.press("새 코드 만들기");
    others.wait_until("the room of a new code", |others| {
        others.relay.count_of_the_rooms == 1
    });
    others.steps(5);
    assert!(shows_a_code(&mut others));
}

#[test]
fn the_relay_gets_the_four_digits_of_a_shown_code_and_none_of_its_secret() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.open_the_list();
    let code = shown_code(&mut others);
    others.steps(100);
    others.relay.came_from_the_room();
    let shown = code.shown();
    let digits: String = shown.chars().filter(char::is_ascii_digit).collect();
    let (of_the_room, rest) = digits.split_at(4);
    let (secret, _) = rest.split_at(7);
    assert_eq!(of_the_room, DIGITS_OF_THE_ROOM);
    let received = &others.relay.received;
    assert!(holds(received, of_the_room.as_bytes()));
    let as_a_number: u32 = secret.parse().unwrap();
    for form in [
        secret.as_bytes().to_vec(),
        shown.as_bytes()[5..].to_vec(),
        as_a_number.to_be_bytes().to_vec(),
        as_a_number.to_le_bytes().to_vec(),
    ] {
        assert!(!holds(received, &form), "{form:?}");
    }
}

#[test]
fn a_question_of_an_approval_that_is_cancelled_leaves_the_choice_until_the_code_ends() {
    let (mut others, _new) = asks_whether_to_add();
    let before = record_of_the_own_devices(&others);
    others.enclave.nobody_confirms();
    others.press("추가");
    others.wait_until("a number for the approval", |others| {
        others.trust.numbers_given == 1
    });
    others.steps(300);
    assert_eq!(others.trust.acts, []);
    assert_eq!(record_of_the_own_devices(&others), before);
    others.time_passes_while_every_end_is_heard(JUST_BEFORE_A_CODE_ENDS);
    for choice in ["추가", "취소"] {
        assert!(others.panel_shows(choice), "{choice}");
    }
    others.time_passes_while_every_end_is_heard(PAST_THE_END_OF_THE_CODE);
    others.wait_until("the end of the code", |others| !results(others).is_empty());
    others.steps(2);
    assert_eq!(results(&others), [PairingResult::CodeExpired]);
    assert!(!others.panel_shows("추가"));
    assert_eq!(others.trust.acts, []);
}

#[test]
fn a_device_of_an_organisation_is_told_to_open_only_the_computers_that_let_it_in() {
    let mut others = WorldWithOthers::of(&[]);
    founds_an_organisation_with_a_colleague(&mut others);
    let group = others.trust.organisation.as_ref().unwrap().group();
    others.relay.serves_the_group(group);
    enters_under_the_name(&mut others, (LAPTOP, LAPTOP));
    assert!(others.panel_shows(
        "플랜드에 추가해요. 집 맥북에서는 쓰는 사람이 이 기기를 추가한 컴퓨터만 열 수 있어요"
    ));
    assert!(!others.panel_shows(OPENS_EVERY_COMPUTER));
    assert!(others.panel_shows("추가"));
    assert_eq!(others.trust.acts, []);
}

#[test]
fn two_presses_within_a_second_make_the_new_device_an_administrator() {
    let mut others = WorldWithOthers::of(&[]);
    founds_an_organisation_with_a_colleague(&mut others);
    let group = others.trust.organisation.as_ref().unwrap().group();
    others.relay.serves_the_group(group);
    let _new = enters_under_the_name(&mut others, (LAPTOP, LAPTOP));
    others.lets_the_elements_be_told();
    let number = others.world.told_number_of("관리자로 지정");
    for _ in 0..2 {
        others.world.tell(Told::Pressed(number));
        assert!(others.panel_shows("관리자 해제"));
    }
}

#[test]
fn a_new_device_whose_name_disguises_itself_is_shown_on_one_line() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let mut new = enters_under_the_name(&mut others, ("집\n 맥\u{202E}북", LAPTOP));
    assert!(others.panel_shows(OPENS_EVERY_COMPUTER));
    let labels = others.panel();
    assert!(!labels.concat().contains(['\n', '\u{202E}']), "{labels:?}");
    others.press("추가");
    new.goes_on_until(&mut others, |new, _| new.was_invited);
    let digits = new.device.card().keys().digits();
    let question = format!("기기 추가: 집 맥북 ({digits})");
    assert_eq!(others.enclave.questions(), [question]);
    assert_eq!(others.world.notice(), Some("집 맥북을 추가했어요"));
}

#[test]
fn a_new_device_whose_name_is_or_looks_taken_gets_a_number_and_the_person_is_told() {
    let decomposed = "\u{110C}\u{1175}\u{11B8} \u{1106}\u{1162}\u{11A8}\u{1107}\u{116E}\u{11A8}";
    for name in [LAPTOP, decomposed, "집 맥북 ", "집 맥\u{200B}북"] {
        let mut others = WorldWithOthers::of(&[LAPTOP]);
        enters_under_the_name(&mut others, (name, &format!("{name} (2)")));
        assert!(others.panel_shows(NAME_IS_TAKEN), "{name:?}");
    }
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    enters_under_the_name(&mut others, (LAPTOP, LAPTOP));
    assert!(!others.panel_shows(NAME_IS_TAKEN));
}

#[test]
fn a_device_whose_person_never_confirms_is_shown_as_not_joined_and_can_be_removed() {
    let (mut others, mut new) = asks_whether_to_add();
    others.press("추가");
    new.goes_on_until(&mut others, |new, _| new.was_invited);
    others.open_the_list();
    assert!(is_shown_as_not_joined(&mut others));
    new.cancels(&others);
    new.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    others.steps(2);
    assert_eq!(results(&others), [PairingResult::Cancelled]);
    let record = others.trust.personal.as_ref().unwrap();
    assert!(record.admits(new.device.id(), seconds()));
    assert!(is_shown_as_not_joined(&mut others));
    others.press_beside(LAPTOP, "관리");
    assert!(is_shown_as_not_joined(&mut others));
    assert!(others.panel_shows("내 기기에서 제거"));
}
