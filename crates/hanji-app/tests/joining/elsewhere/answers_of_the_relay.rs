#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_app::others::why_not::WhyNot;
use hanji_channel::Code;
use hanji_protocol::trust::{PairingResult, StandingOfARelay};
use hanji_trust::{GroupKind, Record};

use super::far_computer::Answering;
use super::pairing::{NewDevice, results, shown_code};
use super::world_with_others::{AT_WORK, LAPTOP, OF_THIS_COMPUTER, WorldWithOthers};
use crate::pressed_keys::command;

const NOT_ADMITTED: &str = "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요";
const OPENED_ONCE_MORE: &str = "이 컴퓨터에서 hanji가 한 번 더 열려서 여기의 연결이 끊겼어요. 여기서 다시 열려면 컴퓨터 선택에서 골라 주세요";
const NOT_VERIFIED: &str = "중계 서버를 확인할 수 없어서 연결하지 않았어요. 네트워크를 바꾸거나 잠시 뒤에 다시 시도해 주세요";
const NOT_CONNECTED: &str = "회사 맥에 연결할 수 없어요. 컴퓨터가 켜져 있고 로그인되어 있는지, 잠자기 상태가 아닌지, 다른 기기에서 열기가 켜져 있는지 확인해 주세요";
const ADDING_WAS_CUT: &str = "추가할 기기와 연결이 끊겼어요. 새 코드로 다시 시도해 주세요";
const JOINING_WAS_CUT: &str = "추가를 마치지 못했어요. 새 코드를 만들어 다시 입력해 주세요";
const CONTINUE: &str = "계속 입력";
const COPY: &str = "복사";
const AN_HOUR: Duration = Duration::from_hours(1);
const LONGER_THAN_A_CODE_IS_WAITED_FOR: Duration = Duration::from_secs(11);
const SHORT_OF_TWENTY_SECONDS: Duration = Duration::from_secs(15);
const PAST_TWENTY_SECONDS: Duration = Duration::from_secs(5);
const LONGEST_FIRST_WAIT_OF_THE_OTHER_END: Duration = Duration::from_secs(1);
const LONGEST_RECONNECTION: Duration = Duration::from_secs(5);

fn is_lost(others: &WorldWithOthers) -> bool {
    others.world.session.app.scene.terminals[0].is_lost
}

fn shows_this_computer(others: &WorldWithOthers) -> bool {
    others
        .world
        .rows_shown(0)
        .iter()
        .any(|row| row == OF_THIS_COMPUTER)
}

fn identity_of_the_group(others: &WorldWithOthers) -> String {
    let group = others.trust.personal.as_ref().map(Record::group).unwrap();
    let digits: Vec<String> = group
        .bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    digits.concat()
}

fn shows_the_identity_of_the_group(others: &mut WorldWithOthers) -> bool {
    let identity = identity_of_the_group(others);
    others
        .panel()
        .iter()
        .any(|label| label.replace(' ', "") == identity)
}

fn gives_the_identity_of_the_group(others: &mut WorldWithOthers) {
    assert!(others.panel_shows(NOT_ADMITTED));
    assert!(shows_the_identity_of_the_group(others));
    others.world.forget();
    others.press(COPY);
    others.steps(1);
    assert_eq!(others.world.copied(), [identity_of_the_group(others)]);
}

#[test]
fn the_identity_of_a_group_that_the_relay_refuses_to_the_holder_is_copied_by_a_button() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let refused = StandingOfARelay::Refused("group not admitted".to_owned());
    others.trust.tell_of_the_relay(GroupKind::Personal, refused);
    others.steps(2);
    others.open_the_list();
    gives_the_identity_of_the_group(&mut others);
    others
        .trust
        .tell_of_the_relay(GroupKind::Personal, StandingOfARelay::Connected);
    others.steps(2);
    assert!(!others.panel_shows(NOT_ADMITTED));
    assert!(!shows_the_identity_of_the_group(&mut others));
}

#[test]
fn the_identity_of_a_group_that_the_relay_refuses_to_the_app_is_in_the_list_until_it_is_taken() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.relay.refuses_with = Some("group not admitted");
    others.choose(AT_WORK);
    others.wait_for_the_notice(NOT_ADMITTED);
    others.open_the_list();
    gives_the_identity_of_the_group(&mut others);
    others.press("닫기");
    others.relay.refuses_with = None;
    others.attach_to(AT_WORK);
    others.open_the_list();
    assert!(!others.panel_shows(NOT_ADMITTED));
    assert!(!shows_the_identity_of_the_group(&mut others));
}

#[test]
fn a_person_who_gets_no_code_from_a_relay_that_refuses_the_group_gets_its_identity() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.relay.refuses_with = Some("group not admitted");
    others.open_the_list();
    others.press("기기 추가");
    others.wait_until("an answer of the relay", |others| {
        others.relay.count_of_the_guests > 0
    });
    others.steps(100);
    others.time_passes(LONGER_THAN_A_CODE_IS_WAITED_FOR);
    gives_the_identity_of_the_group(&mut others);
}

#[test]
fn a_copy_of_the_app_that_was_replaced_says_so_and_connects_only_when_the_person_asks() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.relay.closes_the_member_with("replaced");
    others.wait_for_the_notice(OPENED_ONCE_MORE);
    assert!(is_lost(&others));
    others.time_passes(AN_HOUR);
    others.the_network_changes();
    others.steps(100);
    assert_eq!(others.world.notice(), Some(OPENED_ONCE_MORE));
    assert_eq!(others.relay.count_of_the_guests, 1);
    others.choose(AT_WORK);
    others.wait_until("the channel that the person asked for", |others| {
        !is_lost(others)
    });
    assert_eq!(others.world.notice(), None);
    assert_eq!(others.relay.count_of_the_guests, 2);
}

#[test]
fn the_replaced_copy_shows_the_present_screen_after_a_press_of_connect_again() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.relay.closes_the_member_with("replaced");
    others.wait_for_the_notice(OPENED_ONCE_MORE);
    others.puts_a_screen(AT_WORK, (10, &["지금 화면"]));
    others.open_the_list();
    others.press_beside(AT_WORK, "지금 다시 연결");
    others.wait_until("the present screen", |others| {
        !is_lost(others) && others.world.rows_shown(0)[0] == "지금 화면"
    });
    assert_eq!(others.world.notice(), None);
    assert_eq!(others.relay.count_of_the_guests, 2);
}

#[test]
fn a_computer_whose_tabs_do_not_come_is_given_up_after_twenty_seconds() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    others.computer_mut(AT_WORK).holder.answers_a_first_message = false;
    others.choose(AT_WORK);
    others.wait_until("the channel", |others| {
        others.computer(AT_WORK).count_of_the_openings == 1
    });
    others.time_passes_while_every_end_is_heard(SHORT_OF_TWENTY_SECONDS);
    assert_eq!(others.world.notice(), None);
    others.time_passes(PAST_TWENTY_SECONDS);
    others.wait_for_the_notice(NOT_CONNECTED);
    assert!(shows_this_computer(&others));
    others.computer_mut(AT_WORK).holder.answers_a_first_message = true;
    others.steps(100);
    assert!(shows_this_computer(&others));
    assert!(!others.shows(AT_WORK));
}

#[test]
fn a_relay_that_cannot_be_verified_is_told_and_the_person_gets_no_way_around_it() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.no_longer_trusts_the_authority_of_the_relay();
    others.open_the_list();
    let offered_before = others.panel();
    others.press(AT_WORK);
    others.wait_for_the_notice(NOT_VERIFIED);
    others.steps(100);
    assert_eq!(others.relay.count_of_the_guests, 0);
    assert!(shows_this_computer(&others));
    others.open_the_list();
    assert_eq!(others.panel(), offered_before);
}

#[test]
fn a_computer_that_connects_an_hour_after_it_was_chosen_is_not_opened() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    others.computer_mut(AT_WORK).answering = Answering::IsNotConnected;
    others.choose(AT_WORK);
    others.wait_for_the_notice(NOT_CONNECTED);
    others.world.type_text("a");
    others.time_passes(AN_HOUR);
    others.computer_mut(AT_WORK).answering = Answering::Opens;
    others.steps(100);
    others.time_passes(AN_HOUR);
    others.steps(100);
    others.world.type_text("b");
    assert_eq!(others.world.typed(10), "ab");
    assert!(shows_this_computer(&others));
    assert!(!others.shows(AT_WORK));
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 0);
}

#[test]
fn a_channel_is_open_again_within_five_seconds_after_the_relay_cut_both_ends() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    let began = Instant::now();
    others.cut_every_connection();
    others.computer_mut(AT_WORK).answering = Answering::IsNotConnected;
    others.wait_until("the other end at the relay again", |_| {
        began.elapsed() >= LONGEST_FIRST_WAIT_OF_THE_OTHER_END
    });
    others.computer_mut(AT_WORK).answering = Answering::Opens;
    others.wait_until("another channel", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 2 && !is_lost(others)
    });
    assert!(began.elapsed() < LONGEST_RECONNECTION);
    assert_eq!(others.world.notice(), None);
    assert!(!others.world.labels().contains(&CONTINUE));
    others.world.press(command("2"));
    others.wait_until("the second tab", |others| {
        others.world.shown_tab() == Some(2)
    });
}

#[test]
fn a_build_without_a_relay_says_which_build_to_install() {
    assert_eq!(
        WhyNot::RelayNotNamed.text(""),
        "이 hanji에는 중계 서버가 정해져 있지 않아서 다른 컴퓨터를 열 수 없어요. 중계 서버가 정해진 hanji를 설치해 주세요"
    );
}

#[test]
fn an_approving_device_whose_room_passed_too_much_says_that_a_new_code_is_needed() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.open_the_list();
    let code = shown_code(&mut others);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |_, others| others.panel_shows(LAPTOP));
    others.relay.closes_the_room_with("pairing broken");
    others.wait_until("the end of the pairing", |others| {
        !results(others).is_empty()
    });
    others.steps(2);
    assert_eq!(results(&others), [PairingResult::PairingBroken]);
    assert!(others.panel_shows(ADDING_WAS_CUT));
    assert!(others.panel_shows("새 코드 만들기"));
    assert_eq!(others.trust.acts, []);
}

#[test]
fn a_new_device_whose_room_passed_too_much_says_that_a_new_code_is_needed() {
    let mut others = WorldWithOthers::of(&[]);
    others.open_the_list();
    others.press("코드 입력");
    others.world.confirm(&Code::draw(412).unwrap().shown());
    others.press("참여");
    others.wait_until("the room of the code", |others| {
        others.relay.has_a_guest_in_the_room()
    });
    others.steps(100);
    others.relay.closes_the_room_with("pairing broken");
    others.wait_until("the end of the pairing", |others| {
        !results(others).is_empty()
    });
    others.steps(2);
    assert_eq!(results(&others), [PairingResult::PairingBroken]);
    assert!(others.panel_shows(JOINING_WAS_CUT));
    assert!(others.panel_shows("코드 입력"));
    assert_eq!(others.trust.acts, []);
}
