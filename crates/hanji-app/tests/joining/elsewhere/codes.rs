#![cfg(test)]

use std::time::Duration;

use hanji_app::others::time_of_day::time_of_day;
use hanji_channel::Code;
use hanji_protocol::trust::PairingResult;

use super::clocks_of_a_test::seconds;
use super::pairing::{NewDevice, is_shown_as_not_joined, results, shown_code};
use super::relay_of_a_test::DIGITS_OF_THE_ROOM;
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};

const EXPIRED: &str = "코드가 만료됐어요. 새 코드를 만들어 주세요";
const DID_NOT_MATCH: &str = "입력한 코드가 맞지 않아서 끝냈어요. 새 코드를 만들어 주세요";
const LEFT: &str = "추가할 기기가 연결을 끊었어요. 새 코드로 다시 시도해 주세요";
const LOST_THE_RELAY: &str = "중계 서버와 연결이 끊겨서 추가를 마치지 못했어요. 인터넷 연결을 확인하고 새 코드로 다시 시도해 주세요";
const A_NEW_CODE: &str = "새 코드 만들기";
const A_DEVICE_ENTERED: &str = "기기를 확인하고 있어요";
const SECONDS_WITHOUT_A_CODE: u64 = 600;
const JUST_BEFORE_A_CODE_ENDS: Duration = Duration::from_secs(280);
const PAST_THE_END_OF_THE_CODE: Duration = Duration::from_secs(20);
const JUST_BEFORE_THE_NEXT_CODE: Duration = Duration::from_secs(580);
const PAST_THE_START_OF_THE_NEXT_CODE: Duration = Duration::from_secs(20);

fn member() -> WorldWithOthers {
    WorldWithOthers::of(&[AT_WORK])
}

fn makes_a_code(others: &mut WorldWithOthers) -> Code {
    others.open_the_list();
    shown_code(others)
}

fn shows_a_code(others: &mut WorldWithOthers) -> bool {
    let labels = others.panel();
    labels
        .iter()
        .any(|label| label.starts_with(DIGITS_OF_THE_ROOM))
}

fn wait_for_the_end(others: &mut WorldWithOthers, ended_before: usize) -> PairingResult {
    others.wait_until("the end of the pairing", |others| {
        results(others).len() > ended_before
    });
    others.steps(2);
    *results(others).last().unwrap()
}

fn a_code_fails(others: &mut WorldWithOthers) {
    makes_a_code(others);
    let ended_before = results(others).len();
    let another = Code::draw(412).unwrap();
    let mut new = NewDevice::enters_the_room(others, &another);
    new.goes_on_until(others, |_, others| results(others).len() > ended_before);
    others.steps(2);
    let result = results(others).last().copied();
    assert_eq!(result, Some(PairingResult::CodeDidNotMatch));
}

fn a_device_enters_and_proves_nothing(others: &mut WorldWithOthers) {
    others.relay.tells_that_the_other_end_entered();
    others.wait_until("the device in the room", |others| {
        others.world.labels().contains(&A_DEVICE_ENTERED)
    });
}

fn three_codes_fail(others: &mut WorldWithOthers) {
    for _ in 0..3 {
        a_code_fails(others);
    }
}

fn stop_until(time: &str) -> String {
    format!("코드가 세 번 맞지 않았어요. {time}부터 새 코드를 만들 수 있어요")
}

fn is_stopped_for_ten_minutes(others: &mut WorldWithOthers) {
    let at_most = time_of_day(seconds() + SECONDS_WITHOUT_A_CODE);
    let at_least = time_of_day(seconds() + SECONDS_WITHOUT_A_CODE - 30);
    others.open_the_list();
    let rooms_before = others.relay.count_of_the_rooms;
    others.press("기기 추가");
    others.steps(100);
    let is_told = [at_most, at_least].map(|time| others.panel_shows(&stop_until(&time)));
    assert!(is_told.contains(&true), "{:?}", others.panel());
    assert!(!shows_a_code(others));
    assert_eq!(others.relay.count_of_the_rooms, rooms_before);
}

fn joins(others: &mut WorldWithOthers, mut new: NewDevice) {
    let ended_before = results(others).len();
    new.goes_on_until(others, |_, others| others.panel_shows(LAPTOP));
    others.press("추가");
    new.goes_on_until(others, |new, _| new.was_invited);
    new.joins(others);
    new.goes_on_until(others, |_, others| results(others).len() > ended_before);
    assert_eq!(results(others).last(), Some(&PairingResult::Joined));
}

#[test]
fn a_new_code_ends_the_one_before_it() {
    let mut others = member();
    let before = makes_a_code(&mut others);
    let code = makes_a_code(&mut others);
    assert_ne!(code.shown().to_string(), before.shown().to_string());
    assert_eq!(results(&others), [PairingResult::Cancelled]);
    let mut new = NewDevice::enters_the_room(&others, &before);
    new.goes_on_until(&mut others, |_, others| results(others).len() == 2);
    others.steps(2);
    assert!(others.panel_shows(DID_NOT_MATCH));
    assert!(!others.panel_shows(LAPTOP));
}

#[test]
fn a_code_that_nobody_entered_ends_after_five_minutes() {
    let mut others = member();
    makes_a_code(&mut others);
    others.time_passes_while_every_end_is_heard(JUST_BEFORE_A_CODE_ENDS);
    assert!(shows_a_code(&mut others));
    assert_eq!(results(&others), []);
    others.time_passes_while_every_end_is_heard(PAST_THE_END_OF_THE_CODE);
    let result = wait_for_the_end(&mut others, 0);
    assert_eq!(result, PairingResult::CodeExpired);
    assert!(others.panel_shows(EXPIRED));
    assert!(!shows_a_code(&mut others));
    others.wait_until("the end of the room", |others| {
        others.relay.the_room_was_left()
    });
    let rooms_before = others.relay.count_of_the_rooms;
    others.press(A_NEW_CODE);
    others.wait_until("the room of a new code", |others| {
        others.relay.count_of_the_rooms > rooms_before
    });
    others.steps(5);
    assert!(shows_a_code(&mut others));
}

#[test]
fn an_approval_that_comes_after_the_end_of_the_code_changes_no_record() {
    let mut others = member();
    let code = makes_a_code(&mut others);
    others.time_passes_while_every_end_is_heard(JUST_BEFORE_A_CODE_ENDS);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |_, others| others.panel_shows(LAPTOP));
    others.enclave.nobody_answers_yet();
    others.press("추가");
    others.wait_until("the question of the system", |others| {
        !others.enclave.questions().is_empty()
    });
    others.time_passes_while_every_end_is_heard(PAST_THE_END_OF_THE_CODE);
    let result = wait_for_the_end(&mut others, 0);
    assert_eq!(result, PairingResult::CodeExpired);
    others.enclave.the_person_answers();
    others.steps(500);
    assert_eq!(others.trust.acts, []);
    assert!(others.panel_shows(EXPIRED));
    others.open_the_list();
    assert!(!others.panel_shows(LAPTOP));
}

#[test]
fn a_code_ends_at_once_when_the_person_cancels() {
    let mut others = member();
    makes_a_code(&mut others);
    others.press("취소");
    assert_eq!(wait_for_the_end(&mut others, 0), PairingResult::Cancelled);
    assert!(!shows_a_code(&mut others));
    others.wait_until("the end of the room", |others| {
        others.relay.the_room_was_left()
    });
}

#[test]
fn a_code_ends_at_once_and_says_why_when_the_relay_is_lost() {
    let lose_the_member: fn(&mut WorldWithOthers) = |others| others.relay.cuts_the_member();
    let lose_the_room: fn(&mut WorldWithOthers) = |others| others.relay.closes_the_room();
    for loses in [lose_the_member, lose_the_room] {
        let mut others = member();
        makes_a_code(&mut others);
        loses(&mut others);
        let result = wait_for_the_end(&mut others, 0);
        assert_eq!(result, PairingResult::PairingBroken);
        assert!(!shows_a_code(&mut others));
        assert!(others.panel_shows(LOST_THE_RELAY), "{:?}", others.panel());
        assert!(others.panel_shows(A_NEW_CODE));
    }
}

#[test]
fn a_room_is_left_when_the_connection_of_the_member_is_lost() {
    let mut others = member();
    makes_a_code(&mut others);
    others.relay.cuts_the_member();
    others.wait_until("the end of the room", |others| {
        others.relay.the_room_was_left()
    });
}

#[test]
fn the_third_code_that_fails_stops_the_next_one_for_ten_minutes() {
    let mut others = member();
    for _ in 0..2 {
        a_code_fails(&mut others);
        assert!(others.panel_shows(DID_NOT_MATCH));
        assert!(others.panel_shows(A_NEW_CODE));
        assert!(!others.panel_shows(LAPTOP));
    }
    a_code_fails(&mut others);
    assert!(!others.panel_shows(A_NEW_CODE));
    is_stopped_for_ten_minutes(&mut others);
    others.time_passes(JUST_BEFORE_THE_NEXT_CODE);
    others.open_the_list();
    others.press("기기 추가");
    others.steps(100);
    assert!(!shows_a_code(&mut others));
    others.time_passes(PAST_THE_START_OF_THE_NEXT_CODE);
    makes_a_code(&mut others);
}

#[test]
fn a_device_that_leaves_before_its_proof_uses_the_code_up_and_counts_as_a_failure() {
    let mut others = member();
    for ended_before in 0..3 {
        makes_a_code(&mut others);
        others.relay.tells_that_the_other_end_entered();
        others.relay.tells_that_the_other_end_left();
        let result = wait_for_the_end(&mut others, ended_before);
        assert_eq!(result, PairingResult::OtherEndLeft);
        assert_eq!(others.panel_shows(LEFT), ended_before < 2);
    }
    is_stopped_for_ten_minutes(&mut others);
}

#[test]
fn an_entered_code_that_ends_by_its_time_or_by_the_person_before_a_proof_counts_as_a_failure() {
    let ends_by_its_time: fn(&mut WorldWithOthers) = |others| {
        others.time_passes_while_every_end_is_heard(
            JUST_BEFORE_A_CODE_ENDS + PAST_THE_END_OF_THE_CODE,
        );
    };
    let is_cancelled: fn(&mut WorldWithOthers) = |others| others.press("취소");
    let mut others = member();
    for (ended_before, (ends, how)) in [
        (ends_by_its_time, PairingResult::CodeExpired),
        (is_cancelled, PairingResult::Cancelled),
        (is_cancelled, PairingResult::Cancelled),
    ]
    .into_iter()
    .enumerate()
    {
        makes_a_code(&mut others);
        a_device_enters_and_proves_nothing(&mut others);
        ends(&mut others);
        assert_eq!(wait_for_the_end(&mut others, ended_before), how);
    }
    is_stopped_for_ten_minutes(&mut others);
}

#[test]
fn an_entered_code_that_ends_by_a_new_code_or_with_the_relay_counts_as_a_failure() {
    let mut others = member();
    for _ in 0..3 {
        makes_a_code(&mut others);
        a_device_enters_and_proves_nothing(&mut others);
    }
    others.relay.cuts_the_member();
    let result = wait_for_the_end(&mut others, 2);
    assert_eq!(result, PairingResult::PairingBroken);
    let by_a_new_code = [PairingResult::Cancelled; 2];
    assert_eq!(results(&others)[..2], by_a_new_code);
    is_stopped_for_ten_minutes(&mut others);
}

#[test]
fn a_code_that_nobody_entered_neither_counts_nor_breaks_the_row() {
    let mut others = member();
    a_code_fails(&mut others);
    a_code_fails(&mut others);
    makes_a_code(&mut others);
    others.time_passes_while_every_end_is_heard(JUST_BEFORE_A_CODE_ENDS + PAST_THE_END_OF_THE_CODE);
    let result = wait_for_the_end(&mut others, 2);
    assert_eq!(result, PairingResult::CodeExpired);
    makes_a_code(&mut others);
    others.press("취소");
    let result = wait_for_the_end(&mut others, 3);
    assert_eq!(result, PairingResult::Cancelled);
    a_code_fails(&mut others);
    is_stopped_for_ten_minutes(&mut others);
}

#[test]
fn a_code_that_serves_breaks_the_row() {
    let mut others = member();
    a_code_fails(&mut others);
    a_code_fails(&mut others);
    let code = makes_a_code(&mut others);
    let new = NewDevice::enters_the_room(&others, &code);
    joins(&mut others, new);
    a_code_fails(&mut others);
    makes_a_code(&mut others);
}

#[test]
fn a_restart_of_the_app_does_not_shorten_the_stop() {
    let mut others = member();
    three_codes_fail(&mut others);
    others.start_the_app_again();
    is_stopped_for_ten_minutes(&mut others);
    others.time_passes(JUST_BEFORE_THE_NEXT_CODE + PAST_THE_START_OF_THE_NEXT_CODE);
    makes_a_code(&mut others);
}

#[test]
fn a_restart_of_the_app_after_two_failed_codes_leaves_them_in_the_row() {
    let mut others = member();
    a_code_fails(&mut others);
    a_code_fails(&mut others);
    others.start_the_app_again();
    a_code_fails(&mut others);
    is_stopped_for_ten_minutes(&mut others);
}

#[test]
fn a_code_that_a_device_entered_counts_as_a_failure_when_the_app_ends_before_the_proof() {
    let mut others = member();
    a_code_fails(&mut others);
    a_code_fails(&mut others);
    makes_a_code(&mut others);
    a_device_enters_and_proves_nothing(&mut others);
    others.start_the_app_again();
    is_stopped_for_ten_minutes(&mut others);
}

#[test]
fn a_code_that_a_device_proved_breaks_the_row_when_the_app_ends_before_the_joining() {
    let mut others = member();
    a_code_fails(&mut others);
    a_code_fails(&mut others);
    let code = makes_a_code(&mut others);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |_, others| others.panel_shows(LAPTOP));
    others.start_the_app_again();
    a_code_fails(&mut others);
    makes_a_code(&mut others);
}

pub(super) fn is_approved_and_does_not_join() -> (WorldWithOthers, NewDevice) {
    let mut others = member();
    let code = makes_a_code(&mut others);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |_, others| others.panel_shows(LAPTOP));
    others.press("추가");
    new.goes_on_until(&mut others, |new, _| new.was_invited);
    others.relay.closes_the_room();
    wait_for_the_end(&mut others, 0);
    others.open_the_list();
    assert!(is_shown_as_not_joined(&mut others));
    (others, new)
}

fn is_shown_as_joined_also_after_a_restart(others: &mut WorldWithOthers) {
    others.open_the_list();
    assert!(others.panel_shows(LAPTOP));
    others.trust.attached.clear();
    others.start_the_app_again();
    others.open_the_list();
    assert!(others.panel_shows(LAPTOP));
}

#[test]
fn a_device_that_opens_a_channel_to_this_computer_has_joined() {
    let (mut others, new) = is_approved_and_does_not_join();
    others.trust.attached = vec![new.device.id()];
    others.trust.tell_everything();
    others.steps(2);
    is_shown_as_joined_also_after_a_restart(&mut others);
}

#[test]
fn a_device_to_which_this_computer_opens_a_channel_has_joined() {
    let (mut others, new) = is_approved_and_does_not_join();
    others.adds_a_computer(new.device);
    others.attach_to(LAPTOP);
    is_shown_as_joined_also_after_a_restart(&mut others);
}

#[test]
fn a_device_is_shown_as_not_joined_across_a_restart_of_the_app_until_it_joins() {
    let (mut others, new) = is_approved_and_does_not_join();
    others.start_the_app_again();
    others.open_the_list();
    assert!(is_shown_as_not_joined(&mut others));
    others.press_beside(LAPTOP, "관리");
    assert!(is_shown_as_not_joined(&mut others));
    assert!(others.panel_shows("내 기기에서 제거"));
    let code = makes_a_code(&mut others);
    let again = NewDevice::enters_as(&others, (&code, new.device));
    joins(&mut others, again);
    others.start_the_app_again();
    others.open_the_list();
    assert!(others.panel_shows(LAPTOP));
    assert!(!is_shown_as_not_joined(&mut others));
}
