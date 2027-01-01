#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_app::configuration::copy::KeptCopy;
use hanji_app::others::press::Chosen;
use hanji_channel::{Code, EndReason};
use hanji_protocol::trust::OwnKeys;

use super::changed_relays::{assert_that_nobody_comes_in_an_hour, is_lost, shows_this_computer};
use super::named_relays::NAME_OF_THE_RELAY;
use super::pairing::shown_code;
use super::told_relays::{NAMES_THE_RELAY, holder_of_the_version_before};
use super::world_with_others::{AT_WORK, WorldWithOthers};

pub(super) const NO_RELAY: &str = "중계 서버가 정해져 있지 않아서 다른 컴퓨터와 연결할 수 없어요. ~/.config/hanji/hanjirc에 set relay relay.example.org처럼 중계 서버 주소를 적어 주세요";
pub(super) const HOLDER_IS_OLDER: &str = "터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. hanji를 종료하고 다시 열어 주세요";
const TITLE_OF_THE_LIST: &str = "컴퓨터 선택";
const LONGER_THAN_A_NOTICE_STAYS: Duration = Duration::from_secs(7);

pub(super) fn attached_without_a_relay() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.names_no_relay();
    others.wait_for_the_notice(NO_RELAY);
    others
}

fn assert_that_each_press_shows_nothing_but(text: &str, others: &mut WorldWithOthers) {
    let presses: [fn(&mut WorldWithOthers); 4] = [
        |others| others.press("켜기"),
        |others| others.press(AT_WORK),
        |others| others.press("기기 추가"),
        |others| others.press("코드 입력"),
    ];
    others.open_the_list();
    let list = others.panel();
    assert!(list.iter().any(|label| label == TITLE_OF_THE_LIST));
    for press in presses {
        others.time_passes(LONGER_THAN_A_NOTICE_STAYS);
        assert_eq!(others.world.notice(), None);
        press(others);
        assert_eq!(others.world.notice(), Some(text));
        others.steps(20);
        assert_eq!(others.panel(), list);
    }
    assert_eq!(others.trust.numbers_asked_for, 0);
    assert_eq!(others.enclave.questions(), [""; 0]);
    assert_eq!(others.trust.acts, []);
    assert!(!others.trust.is_open);
    let shown = others.world.session.shown_computer();
    assert_eq!(shown, Chosen::ThisComputer);
    assert!(shows_this_computer(others));
    assert_that_nobody_comes_in_an_hour(others);
    assert_eq!(others.relay.count_of_the_guests, 0);
}

#[test]
fn without_a_relay_each_press_that_needs_one_shows_how_to_name_it_and_does_nothing_else() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    assert_that_each_press_shows_nothing_but(NO_RELAY, &mut others);
}

#[test]
fn beside_a_holder_of_the_version_before_each_such_press_says_so_and_does_nothing_else() {
    let mut others = WorldWithOthers::beside(holder_of_the_version_before(), &[AT_WORK]);
    others.world.put_the_program("hanji-holder");
    others.write_the_lines_of_the_user(NAMES_THE_RELAY);
    others.start_the_app_again();
    assert_that_each_press_shows_nothing_but(HOLDER_IS_OLDER, &mut others);
}

#[test]
fn a_computer_on_which_hanji_was_just_installed_shows_how_to_name_a_relay() {
    let mut others = WorldWithOthers::without_a_relay(&[]);
    others.removes_the_files_of_the_person();
    let kept = KeptCopy::in_the_home(&others.world.folder).folder;
    fs::remove_file(kept.with_added_extension("relay")).unwrap();
    others.trust.keys = OwnKeys::NotMade;
    others.start_the_app_again();
    others.open_the_list();
    others.press("코드 입력");
    assert_eq!(others.world.notice(), Some(NO_RELAY));
    assert!(others.panel_shows(TITLE_OF_THE_LIST));
    assert_eq!(others.trust.heard, []);
    assert_that_nobody_comes_in_an_hour(&mut others);
}

#[test]
fn connecting_again_without_a_relay_shows_how_to_name_one_and_leaves_the_rows_faint() {
    let mut others = attached_without_a_relay();
    others.world.click_the_notice();
    assert_eq!(others.world.notice(), None);
    others.open_the_list();
    others.press_beside(AT_WORK, "지금 다시 연결");
    assert_eq!(others.world.notice(), Some(NO_RELAY));
    assert!(others.shows(AT_WORK));
    assert!(is_lost(&others));
    assert_that_nobody_comes_in_an_hour(&mut others);
    assert!(is_lost(&others));
}

#[test]
fn a_code_that_is_entered_after_the_relay_was_taken_away_shows_how_to_name_one() {
    let mut others = WorldWithOthers::of(&[]);
    others.open_the_list();
    others.press("코드 입력");
    others.names_no_relay();
    assert_eq!(others.world.notice(), None);
    others.world.confirm(&Code::draw(412).unwrap().shown());
    let page = others.panel();
    others.press("참여");
    assert_eq!(others.world.notice(), Some(NO_RELAY));
    others.steps(50);
    assert_eq!(others.world.notice(), Some(NO_RELAY));
    assert_eq!(others.panel(), page);
    assert_eq!(others.relay.count_of_the_guests, 0);
}

#[test]
fn the_press_that_showed_how_to_name_a_relay_makes_a_code_once_the_line_is_written() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    others.open_the_list();
    others.press("기기 추가");
    assert_eq!(others.world.notice(), Some(NO_RELAY));
    others.names_the_relay(NAME_OF_THE_RELAY);
    shown_code(&mut others);
    assert_eq!(others.relay.count_of_the_rooms, 1);
    assert_eq!(others.other_relay.count_of_the_rooms, 0);
}

#[test]
fn a_channel_that_ended_for_another_reason_says_that_no_relay_is_named_too() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others
        .computer_mut(AT_WORK)
        .ends_the_channel_with(EndReason::NotAMember);
    others.wait_until("the notice of the end", |others| {
        others.world.notice().is_some()
    });
    others.names_no_relay();
    others.wait_for_the_notice(NO_RELAY);
}

#[test]
fn the_person_goes_back_to_this_computer_without_a_relay() {
    let mut others = attached_without_a_relay();
    others.choose_this_computer();
    others.wait_until("this computer", |others| {
        others.world.session.shown_computer() == Chosen::ThisComputer
            && shows_this_computer(others)
            && !is_lost(others)
    });
    assert_eq!(others.world.notice(), None);
}
