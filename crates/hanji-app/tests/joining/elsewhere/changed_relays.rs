#![cfg(test)]

use std::fs;
use std::time::{Duration, Instant};

use hanji_app::others::why_not::WhyNot;
use hanji_protocol::trust::PairingResult;
use hanji_trust::GroupKind;

use super::device::Device;
use super::named_relays::{NAME_OF_THE_OTHER_RELAY, NAME_OF_THE_RELAY};
use super::pairing::{enters_a_code_from, results, shown_code};
use super::world_with_others::{AT_WORK, OF_THIS_COMPUTER, WorldWithOthers, record_founded_by};
use crate::pressed_keys::command;

const JUST_CUT: &str = "회사 맥과 방금 연결이 끊겼어요. 다시 연결하고 있어요";
const CUT_THREE_MINUTES_AGO: &str = "회사 맥과 3분 전에 연결이 끊겼어요. 다시 연결하고 있어요";
const NOT_ADMITTED: &str = "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요";
const OPENED_ONCE_MORE: &str = "이 컴퓨터에서 hanji가 한 번 더 열려서 여기의 연결이 끊겼어요. 여기서 다시 열려면 컴퓨터 선택에서 골라 주세요";
const ADDING_WAS_CUT: &str = "중계 서버와 연결이 끊겨서 추가를 마치지 못했어요. 인터넷 연결을 확인하고 새 코드로 다시 시도해 주세요";
const JOINING_WAS_CUT: &str = "추가를 마치지 못했어요. 새 코드를 만들어 다시 입력해 주세요";
const WAYS_TO_LEAVE_THE_RELAY: [(&str, Option<&str>); 2] = [
    ("set relay other.example.org", Some(NAME_OF_THE_OTHER_RELAY)),
    ("set relay off", None),
];
const LONGEST_END: Duration = Duration::from_secs(1);
const LONGEST_FIRST_WAIT: Duration = Duration::from_secs(1);
const AN_HOUR: Duration = Duration::from_hours(1);

pub(super) fn is_lost(others: &WorldWithOthers) -> bool {
    let terminals = &others.world.session.app.scene.terminals;
    terminals.iter().all(|terminal| terminal.is_lost)
}

pub(super) fn shows_this_computer(others: &WorldWithOthers) -> bool {
    others.world.rows_shown(0)[0] == OF_THIS_COMPUTER
}

fn attached_to_the_second_tab() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.puts_a_screen(AT_WORK, (20, &["둘째"]));
    others.world.press(command("2"));
    others.wait_until("the second tab", |others| {
        others.world.shown_tab() == Some(2)
    });
    others
}

pub(super) fn assert_that_nobody_comes_in_an_hour(others: &mut WorldWithOthers) {
    let before = [&others.relay, &others.other_relay].map(|relay| relay.count_of_the_guests);
    others.time_passes(AN_HOUR);
    others.the_network_changes();
    others.this_computer_sleeps_for(AN_HOUR);
    others.steps(100);
    let after = [&others.relay, &others.other_relay].map(|relay| relay.count_of_the_guests);
    assert_eq!(after, before);
}

#[test]
fn the_window_goes_over_to_another_relay_and_shows_its_tab_again_once_both_are_there() {
    let mut others = attached_to_the_second_tab();
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    let began = Instant::now();
    others.wait_until("the end at the relay before", |others| {
        !others.relay.has_a_member() && others.other_relay.has_a_member()
    });
    assert!(began.elapsed() < LONGEST_END, "{:?}", began.elapsed());
    others.wait_for_the_notice(JUST_CUT);
    assert!(is_lost(&others));
    others.puts_a_screen(AT_WORK, (20, &["지금 화면"]));
    others.the_other_computers_go_over_to_the_other_relay();
    others.time_passes(Duration::from_mins(1));
    others.wait_until("the present rows", |others| {
        !is_lost(others) && others.world.rows_shown(0)[0] == "지금 화면"
    });
    assert_eq!(others.world.shown_tab(), Some(2));
    assert_eq!(others.world.notice(), None);
    assert_eq!(others.other_relay.count_of_the_guests, 1);
}

#[test]
fn a_computer_that_went_over_alone_is_told_with_the_time_since_the_cut() {
    let mut others = attached_to_the_second_tab();
    others.the_other_computers_go_over_to_the_other_relay();
    others
        .other_relay
        .says(&hanji_channel::Envelope::NotConnected(
            others.device(AT_WORK),
        ));
    others.wait_for_the_notice(JUST_CUT);
    others.time_passes(Duration::from_mins(3));
    others.wait_for_the_notice(CUT_THREE_MINUTES_AGO);
    assert!(is_lost(&others));
}

#[test]
fn a_window_that_shows_this_computer_begins_no_connection_at_another_relay() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    assert_that_nobody_comes_in_an_hour(&mut others);
    assert_eq!(others.other_relay.count_of_the_guests, 0);
}

#[test]
fn the_same_relay_and_the_default_configuration_keep_the_channel() {
    let mut others = attached_to_the_second_tab();
    let relay = Some(NAME_OF_THE_RELAY);
    others.saves_the_lines(("set relay relay.example.org\nset font-size 15", relay));
    others.saves_the_lines(("set relay wss://Relay.example.org", relay));
    others.chooses_the_default_configuration();
    others.steps(100);
    others.chooses_the_default_configuration();
    fs::remove_file(others.world.folder.join(".config/hanji/hanjirc")).unwrap();
    others.steps(500);
    assert!(!is_lost(&others));
    assert_eq!(others.relay.count_of_the_guests, 1);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);
}

#[test]
fn another_relay_that_refuses_the_group_is_told_and_the_one_before_is_not_asked() {
    let mut others = attached_to_the_second_tab();
    others.other_relay.refuses_with = Some("group not admitted");
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    others.wait_for_the_notice(NOT_ADMITTED);
    others.time_passes(Duration::from_mins(1));
    others.steps(50);
    assert_eq!(others.relay.count_of_the_guests, 1);
}

#[test]
fn a_failed_attempt_at_another_relay_is_followed_by_the_first_wait() {
    let mut others = attached_to_the_second_tab();
    others.relay.is_away = true;
    others.other_relay.is_away = true;
    others.cut_every_connection();
    for _ in 0..12 {
        others.time_passes(Duration::from_mins(1));
        others.steps(10);
    }
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    others.wait_until("the first attempt", |others| {
        others.other_relay.count_of_the_guests == 1
    });
    others.steps(50);
    others.time_passes(LONGEST_FIRST_WAIT);
    others.wait_until("the next attempt", |others| {
        others.other_relay.count_of_the_guests >= 2
    });
}

#[test]
fn the_refusal_of_a_relay_is_not_shown_after_another_one_was_named() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.relay.refuses_with = Some("group not admitted");
    others.choose(AT_WORK);
    others.wait_for_the_notice(NOT_ADMITTED);
    others.open_the_list();
    assert!(others.panel_shows(NOT_ADMITTED));
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    assert!(!others.panel_shows(NOT_ADMITTED));
}

#[test]
fn a_copy_that_was_replaced_at_the_relay_before_connects_to_the_next_one_by_itself() {
    let mut others = attached_to_the_second_tab();
    others.relay.closes_the_member_with("replaced");
    others.wait_for_the_notice(OPENED_ONCE_MORE);
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    others.the_other_computers_go_over_to_the_other_relay();
    others.steps(5);
    assert_ne!(others.world.notice(), Some(OPENED_ONCE_MORE));
    others.time_passes(Duration::from_mins(1));
    others.wait_until("the present rows", |others| !is_lost(others));
    assert_eq!(others.world.notice(), None);
}

#[test]
fn a_code_ends_with_its_relay() {
    for saved in WAYS_TO_LEAVE_THE_RELAY {
        let mut others = WorldWithOthers::of(&[AT_WORK]);
        others.open_the_list();
        shown_code(&mut others);
        others.saves_the_lines(saved);
        others.wait_until("the end of the room", |others| {
            others.relay.the_room_was_left()
        });
        assert!(others.panel_shows(ADDING_WAS_CUT));
        assert_eq!(results(&others), [PairingResult::PairingBroken]);
        assert_eq!(others.trust.acts, []);
        others.steps(50);
        assert_eq!(others.other_relay.count_of_the_guests, 0);
    }
}

#[test]
fn a_device_that_entered_a_code_ends_the_pairing_with_the_relay() {
    let mut others = WorldWithOthers::of(&[]);
    let device = Device::named(AT_WORK, 80);
    let record = record_founded_by(&device, (GroupKind::Personal, &[]));
    let mut other = enters_a_code_from(&mut others, (device, record));
    other.withholds_the_record = true;
    other.goes_on_until(&mut others, |other, _| other.has_approved);
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    others.wait_until("the end of the room", |others| {
        others.relay.the_room_was_left()
    });
    assert!(others.panel_shows(JOINING_WAS_CUT));
    assert!(others.trust.personal.is_none());
    assert_eq!(others.trust.acts, []);
}

#[test]
fn a_choice_that_is_not_there_yet_ends_with_its_relay() {
    let not_connected = WhyNot::NotConnected.text(AT_WORK);
    for saved in WAYS_TO_LEAVE_THE_RELAY {
        let mut others = WorldWithOthers::of(&[AT_WORK]);
        others.computer_mut(AT_WORK).holder.answers_a_first_message = false;
        others.choose(AT_WORK);
        others.wait_until("the channel", |others| {
            others.computer(AT_WORK).count_of_the_openings == 1
        });
        assert_eq!(others.world.notice(), None);
        others.saves_the_lines(saved);
        others.wait_for_the_notice(&not_connected);
        others.steps(50);
        assert!(shows_this_computer(&others));
        assert_eq!(others.other_relay.count_of_the_guests, 0);
    }
}

#[test]
fn a_computer_that_names_another_relay_is_not_connected() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    others.choose(AT_WORK);
    others.wait_for_the_notice(&WhyNot::NotConnected.text(AT_WORK));
    assert!(shows_this_computer(&others));
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 0);
    assert_eq!(others.relay.count_of_the_guests, 0);
}

#[test]
fn the_default_configuration_after_one_without_a_relay_begins_no_connection() {
    let mut others = attached_to_the_second_tab();
    others.names_no_relay();
    others.chooses_the_default_configuration();
    assert_that_nobody_comes_in_an_hour(&mut others);
}

#[test]
fn a_window_without_a_relay_makes_no_attempt_until_one_is_named_again() {
    let mut others = attached_to_the_second_tab();
    others.names_no_relay();
    let began = Instant::now();
    others.wait_until("the end at the relay", |others| {
        !others.relay.has_a_member() && is_lost(others)
    });
    assert!(began.elapsed() < LONGEST_END, "{:?}", began.elapsed());
    others.wait_for_the_notice(&WhyNot::RelayNotNamed.text(AT_WORK));
    assert_that_nobody_comes_in_an_hour(&mut others);
    others.open_the_list();
    others.press_beside(AT_WORK, "지금 다시 연결");
    others.press("닫기");
    assert_that_nobody_comes_in_an_hour(&mut others);
    others.names_the_relay(NAME_OF_THE_RELAY);
    others.wait_until("the present rows", |others| !is_lost(others));
    assert_eq!(others.world.notice(), None);
    assert_eq!(others.world.shown_tab(), Some(2));
}

#[test]
fn an_app_that_was_never_told_a_relay_opens_no_computer_and_begins_no_connection() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    others.choose(AT_WORK);
    others.wait_for_the_notice(&WhyNot::RelayNotNamed.text(AT_WORK));
    assert!(shows_this_computer(&others));
    assert_that_nobody_comes_in_an_hour(&mut others);
    assert_eq!(others.told_relays_that_differ_from_the_one_before(), []);
}
