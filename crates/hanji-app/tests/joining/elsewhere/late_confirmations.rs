#![cfg(test)]

use std::fs;
use std::path::Path;
use std::time::Duration;

use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};
use hanji_trust::Act;

use super::approving::holds;
use super::clocks_of_a_test::seconds;
use super::pairing::{NewDevice, shown_code};
use super::trusting::IS_OFF;
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};

const COUNTS_NO_LONGER: &str =
    "확인이 만료돼서 적용하지 못했어요. 다시 시도하고 1분 안에 확인해 주세요";
const TWO_MINUTES: Duration = Duration::from_mins(2);
const LONGER_THAN_A_NUMBER_HOLDS: Duration = Duration::from_secs(70);
const BYTES_OF_A_SIGNATURE: usize = 64;

fn waits_for_the_question(others: &mut WorldWithOthers) {
    others.wait_until("the question of the system", |others| {
        !others.enclave.questions().is_empty()
    });
}

fn the_number_is_no_longer_valid(others: &mut WorldWithOthers) {
    let refused = AnswerToAnAct::Refused(ActRefusal::NumberNotValid);
    others.trust.answers_with = Some(refused);
}

pub(super) fn files_that_hold(folder: &Path, searched: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            found.extend(files_that_hold(&entry.path(), searched));
        } else if kind.is_file() && holds(&fs::read(entry.path()).unwrap(), searched) {
            found.push(entry.path().display().to_string());
        }
    }
    found
}

#[test]
fn a_turning_on_that_is_confirmed_after_two_minutes_is_told_and_handed_over_once() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.enclave.nobody_answers_yet();
    others.open_the_list();
    others.press("켜기");
    waits_for_the_question(&mut others);
    others.time_passes(TWO_MINUTES);
    the_number_is_no_longer_valid(&mut others);
    others.enclave.the_person_answers();
    others.wait_for_the_notice(COUNTS_NO_LONGER);
    others.steps(300);
    assert!(others.panel_shows(IS_OFF));
    assert_eq!(others.trust.acts.len(), 1);
    assert_eq!(others.trust.numbers_given, 1);
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn an_approval_that_is_confirmed_too_late_is_kept_and_given_nowhere() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.open_the_list();
    let code = shown_code(&mut others);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |_, others| others.panel_shows(LAPTOP));
    others.enclave.nobody_answers_yet();
    others.press("추가");
    waits_for_the_question(&mut others);
    others.time_passes_while_every_end_is_heard(LONGER_THAN_A_NUMBER_HOLDS);
    the_number_is_no_longer_valid(&mut others);
    others.enclave.the_person_answers();
    new.goes_on_until(&mut others, |_, others| {
        others.world.notice() == Some(COUNTS_NO_LONGER)
    });
    others.steps(300);
    others.relay.came_from_the_room();

    let Act::State(approval) = others.trust.last_act() else {
        panic!("{:?} is no approval", others.trust.last_act());
    };
    let signed = approval.to_bytes();
    let signature = &signed[signed.len() - BYTES_OF_A_SIGNATURE..];
    let files = files_that_hold(&others.world.folder, signature);
    assert!(files.is_empty(), "{files:?}");
    assert!(!holds(&others.relay.received, signature));
    let at_work = others.computer(AT_WORK);
    assert!(at_work.has_an_open_channel());
    assert!(!at_work.statements.contains(approval));

    let record = others.trust.personal.as_ref().unwrap();
    assert!(!record.admits(new.device.id(), seconds()));
    assert!(!new.was_invited);
    assert_eq!(others.trust.acts.len(), 1);
}
