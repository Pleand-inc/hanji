#![cfg(test)]

use std::time::Duration;

use hanji_channel::{Code, PairingEnd};
use hanji_protocol::trust::PairingResult;
use hanji_trust::Record;

use super::clocks_of_a_test::seconds;
use super::device::approve;
use super::pairing::{NewDevice, results};
use super::shell_of_a_test::{Ended, RunningCommand, run};
use super::trusting::last_body;
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};

const LINES_WITH_THE_CODE: usize = 4;
const GIVE_THE_CODE: &str =
    "추가할 기기에서 이 코드를 입력해 주세요. 이 코드를 다른 사람에게 보내지 마세요";
const CHECKS_THE_DEVICE: &str = "기기를 확인하고 있어요";
const COMPARE_THE_DIGITS: &str =
    "추가할 기기에 같은 숫자가 보일 때만 추가해 주세요. 이름은 그 기기가 보낸 거예요";
const OPENS_EVERY_COMPUTER: &str =
    "집 맥북에서 내 기기 중 다른 기기에서 열기가 켜져 있는 모든 컴퓨터를 열 수 있어요";
const ANSWER_HERE: &str = "이 컴퓨터의 화면에서 확인해 주세요";
const ADDED: &str = "집 맥북을 추가했어요";
const WAITS_FOR_THE_JOINING: &str = "집 맥북에서 참여를 확인하면 끝나요";
const FINISHED: &str = "추가를 마쳤어요";
const NOT_JOINED: &str =
    "추가했지만 아직 참여하지 않았어요. 새 코드를 만들어 그 기기에서 입력하면 마칠 수 있어요";
const NO_OWN_GROUP: &str = "내 기기가 아직 없어요. hanji device create-group으로 만들어 주세요";
const EXPIRED: &str = "코드가 만료됐어요. 새 코드를 만들어 주세요";
const DID_NOT_MATCH: &str = "입력한 코드가 맞지 않아서 끝냈어요. 새 코드를 만들어 주세요";
const NOT_CONFIRMED: &str = "확인하지 않아서 그만뒀어요";
const NOT_ADMITTED: &str = "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요";
const PAST_THE_END_OF_A_CODE: Duration = Duration::from_secs(301);
const LONGER_THAN_A_CODE_IS_WAITED_FOR: Duration = Duration::from_secs(11);

pub(super) fn code_shown_by(others: &mut WorldWithOthers, add: &RunningCommand) -> Code {
    others.wait_until("the code of the command", |_| {
        add.lines().len() >= LINES_WITH_THE_CODE
    });
    others.wait_until("the room of the code", |others| {
        others.relay.has_a_guest_in_the_room() && !others.relay.the_room_was_left()
    });
    Code::typed(&add.lines()[0]).unwrap()
}

pub(super) fn adds_a_device_that_was_invited() -> (WorldWithOthers, RunningCommand, NewDevice) {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |new, _| new.was_invited);
    (others, add, new)
}

fn joins(others: &mut WorldWithOthers, new: &mut NewDevice) {
    let ended_before = results(others).len();
    new.joins(others);
    new.goes_on_until(others, |_, others| results(others).len() > ended_before);
    assert_eq!(results(others).last(), Some(&PairingResult::Joined));
}

#[test]
fn a_device_is_added_with_one_question_and_without_a_press() {
    let (mut others, add, mut new) = adds_a_device_that_was_invited();
    let digits = new.device.card().keys().digits();
    let question = format!("기기 추가: {LAPTOP} ({digits}). hanji 명령이 요청했어요");
    assert_eq!(others.enclave.questions(), [question]);
    assert_eq!(*last_body(&others), approve(new.device.card()));
    assert_eq!(others.world.notice(), Some(ADDED));
    joins(&mut others, &mut new);

    let ended = add.ends(&mut others);
    assert_eq!((ended.status, ended.problems.as_str()), (Some(0), ""));
    let mut lines = ended.lines;
    lines.retain(|line| line != CHECKS_THE_DEVICE);
    let code = lines[0].clone();
    assert_eq!(code.split(' ').map(str::len).collect::<Vec<_>>(), [4, 4, 4]);
    assert!(lines[3].ends_with("까지 쓸 수 있어요"), "{lines:?}");
    lines.remove(3);
    let expected = [
        code.as_str(),
        GIVE_THE_CODE,
        &format!("hanji device join {code}"),
        &format!("{LAPTOP} ({digits})"),
        COMPARE_THE_DIGITS,
        OPENS_EVERY_COMPUTER,
        ANSWER_HERE,
        ADDED,
        WAITS_FOR_THE_JOINING,
        FINISHED,
    ];
    assert_eq!(lines, expected);
}

#[test]
fn the_new_device_is_named_while_the_system_still_asks() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.enclave.nobody_answers_yet();
    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    let mut new = NewDevice::enters_the_room(&others, &code);
    let digits = new.device.card().keys().digits();
    new.goes_on_until(&mut others, |_, _| {
        add.says(&format!("{LAPTOP} ({digits})"))
    });
    assert_eq!(others.trust.acts, []);
    others.enclave.the_person_answers();
    new.goes_on_until(&mut others, |new, _| new.was_invited);
}

#[test]
fn a_device_that_was_approved_and_does_not_join_ends_the_command_and_joins_with_a_new_code() {
    let (mut others, add, mut new) = adds_a_device_that_was_invited();
    new.cancels(&others);
    new.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    let ended = add.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{NOT_JOINED}\n"));
    others.enclave.questions();

    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    let mut again = NewDevice::enters_as(&others, (&code, new.device));
    again.goes_on_until(&mut others, |again, _| again.was_invited);
    joins(&mut others, &mut again);
    assert_eq!(add.ends(&mut others).status, Some(0));
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn an_approval_that_the_person_cancels_is_told_to_the_new_device() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let before = others.trust.personal.as_ref().map(Record::to_bytes);
    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    others.enclave.nobody_confirms();
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |new, _| new.ended.is_some());
    assert_eq!(new.ended, Some(PairingEnd::NotApproved));
    let ended = add.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{NOT_CONFIRMED}\n"));
    let after = others.trust.personal.as_ref().map(Record::to_bytes);
    assert_eq!(after, before);
}

#[test]
fn a_computer_in_no_own_group_makes_no_code() {
    let mut others = WorldWithOthers::of(&[]);
    let ended = run(&mut others, &["add"]);
    assert_eq!(ended, Ended::without_its_end(NO_OWN_GROUP));
    assert_eq!(others.relay.count_of_the_rooms, 0);
}

#[test]
fn a_code_that_nobody_enters_ends_the_command() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let add = RunningCommand::begin(&others, &["add"]);
    code_shown_by(&mut others, &add);
    others.time_passes_while_every_end_is_heard(PAST_THE_END_OF_A_CODE);
    let ended = add.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{EXPIRED}\n"));
}

#[test]
fn after_three_codes_that_failed_the_command_says_when_the_next_can_be_made() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    for _ in 0..3 {
        let ended_before = results(&others).len();
        let add = RunningCommand::begin(&others, &["add"]);
        code_shown_by(&mut others, &add);
        let another = Code::draw(412).unwrap();
        let mut new = NewDevice::enters_the_room(&others, &another);
        new.goes_on_until(&mut others, |_, others| {
            results(others).len() > ended_before
        });
        let ended = add.ends(&mut others);
        assert_eq!(ended.status, Some(1));
        let is_told = ended.problems.starts_with(DID_NOT_MATCH)
            || ended.problems.starts_with("코드가 세 번 맞지 않았어요. ");
        assert!(is_told, "{}", ended.problems);
    }
    let rooms_before = others.relay.count_of_the_rooms;
    let ended = run(&mut others, &["add"]);
    assert_eq!(ended.status, Some(1));
    assert!(ended.problems.starts_with("코드가 세 번 맞지 않았어요. "));
    assert!(ended.problems.ends_with("부터 새 코드를 만들 수 있어요\n"));
    assert_eq!(others.relay.count_of_the_rooms, rooms_before);
}

#[test]
fn a_group_that_the_relay_refuses_is_told_with_its_identity() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.relay.refuses_with = Some("group not admitted");
    let add = RunningCommand::begin(&others, &["add"]);
    others.wait_until("an answer of the relay", |others| {
        others.relay.count_of_the_guests > 0
    });
    others.steps(100);
    others.time_passes(LONGER_THAN_A_CODE_IS_WAITED_FOR);
    let group = others.trust.personal.as_ref().map(Record::group).unwrap();
    let identity: Vec<String> = group
        .bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let told = format!("{NOT_ADMITTED}\n{}", identity.concat());
    assert_eq!(add.ends(&mut others), Ended::without_its_end(&told));
}

#[test]
fn a_command_that_is_ended_takes_its_code_back() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let add = RunningCommand::begin(&others, &["add"]);
    let before = code_shown_by(&mut others, &add);
    add.gets_killed(&mut others);
    assert_eq!(results(&others), [PairingResult::Cancelled]);
    others.wait_until("the end of the room", |others| {
        others.relay.the_room_was_left()
    });
    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    assert_ne!(code.shown().to_string(), before.shown().to_string());
}

#[test]
fn a_device_joins_also_after_the_command_that_approved_it_was_ended() {
    let (mut others, add, mut new) = adds_a_device_that_was_invited();
    add.gets_killed(&mut others);
    joins(&mut others, &mut new);
    let record = others.trust.personal.as_ref().unwrap();
    assert!(record.admits(new.device.id(), seconds()));
}
