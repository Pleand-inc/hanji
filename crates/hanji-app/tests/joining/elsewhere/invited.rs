#![cfg(test)]

use hanji_protocol::trust::PairingResult;
use hanji_trust::GroupKind;

use super::device::Device;
use super::pairing::{ApprovingDevice, enters_a_code_from, results};
use super::world_with_others::{AT_WORK, WorldWithOthers, record_founded_by};

const JOINED: &str = "내 기기에 참여했어요. 회사 맥에서 추가했어요";
const NOT_FINISHED: &str = "추가를 마치지 못했어요. 새 코드를 만들어 다시 입력해 주세요";

fn enters_a_code_of_the_office(others: &mut WorldWithOthers) -> ApprovingDevice {
    let device = Device::named(AT_WORK, 80);
    let record = record_founded_by(&device, (GroupKind::Personal, &[]));
    enters_a_code_from(others, (device, record))
}

fn keeps_the_record_of(others: &mut WorldWithOthers, other: &ApprovingDevice) {
    let kept = others.trust.personal.as_ref().unwrap();
    assert_eq!(kept.to_bytes(), other.record.to_bytes());
    assert!(others.panel_shows("내 기기"));
    assert!(others.panel_shows(AT_WORK));
}

#[test]
fn a_device_that_joined_keeps_the_record_and_names_the_group_and_who_let_it_in() {
    let mut others = WorldWithOthers::of(&[]);
    let mut other = enters_a_code_of_the_office(&mut others);
    other.invites(&mut others);
    others.press("참여");
    other.goes_on_until(&mut others, |other, _| other.has_joined);
    others.wait_for_the_notice(JOINED);
    others.steps(3);
    keeps_the_record_of(&mut others, &other);
}

#[test]
fn a_joining_that_nobody_confirms_keeps_nothing_and_a_new_code_asks_again() {
    let mut others = WorldWithOthers::of(&[]);
    let mut other = enters_a_code_of_the_office(&mut others);
    other.invites(&mut others);
    others.enclave.nobody_confirms();
    others.press("참여");
    others.wait_until("a number for the joining", |others| {
        others.trust.numbers_given == 1
    });
    others.steps(300);
    assert_eq!(others.trust.acts, []);
    assert!(others.trust.personal.is_none());
    others.press("취소");
    other.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    assert_eq!(results(&others), [PairingResult::Cancelled]);
    assert!(!other.has_joined);
    others.open_the_list();
    assert!(!others.panel_shows(AT_WORK));

    others.enclave.the_person_confirms_again();
    others.enclave.questions();
    let mut again = enters_a_code_of_the_office(&mut others);
    again.invites(&mut others);
    others.press("참여");
    again.goes_on_until(&mut others, |again, _| again.has_joined);
    let digits = again.device.card().keys().digits();
    let asked = others.enclave.questions();
    assert_eq!(
        asked.last(),
        Some(&format!("내 기기 참여: 회사 맥 ({digits})"))
    );
    others.steps(3);
    keeps_the_record_of(&mut others, &again);
}

#[test]
fn a_new_device_that_was_cut_off_before_its_record_came_says_that_a_new_code_is_needed() {
    let mut others = WorldWithOthers::of(&[]);
    let mut other = enters_a_code_of_the_office(&mut others);
    other.withholds_the_record = true;
    other.goes_on_until(&mut others, |other, _| other.has_approved);
    others.relay.closes_the_room();
    others.wait_until("the end of the pairing", |others| {
        !results(others).is_empty()
    });
    others.steps(2);
    assert!(others.panel_shows(NOT_FINISHED));
    assert!(others.trust.personal.is_none());
    assert_eq!(others.trust.acts, []);
}
