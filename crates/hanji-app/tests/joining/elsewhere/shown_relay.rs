#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_app::others::press::Chosen;
use hanji_configuration::pipe::shape::Point;
use hanji_protocol::closing::Reason;
use hanji_protocol::trust::{OpenRemoval, OwnKeys, StatementIdentity};
use hanji_protocol::versions::SPOKEN;

use super::acts_without_a_relay::the_last_act_waits_as_the_removal_of;
use super::device::remove;
use super::named_relays::{NAME_OF_THE_OTHER_RELAY, NAME_OF_THE_RELAY};
use super::presses_without_a_relay::{HOLDER_IS_OLDER, NO_RELAY};
use super::told_relays::{NAMES_THE_RELAY, holder_of_the_version_before};
use super::trusting::{IS_OFF, IS_ON, is_open_to_others, open_removal};
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};

const TITLE_OF_THE_SETTINGS: &str = "이 컴퓨터의 연결 설정";
const THE_RELAY: &str = "중계 서버 relay.example.org";
const BEFORE_A_HOST: &str = "중계 서버 ";

fn settings_of_this_computer(others: &mut WorldWithOthers) -> Vec<String> {
    let labels = others.panel().into_iter();
    labels
        .skip_while(|label| label != TITLE_OF_THE_SETTINGS)
        .skip(1)
        .collect()
}

fn assert_that_the_settings_begin_with(texts: [&str; 2], others: &mut WorldWithOthers) {
    let settings = settings_of_this_computer(others);
    assert_eq!(settings[..2], texts, "{settings:?}");
}

fn assert_that_no_relay_is_spoken_of(others: &mut WorldWithOthers) {
    let settings = settings_of_this_computer(others);
    assert_eq!(settings[0], IS_OFF, "{settings:?}");
    let speaks_of_it = |label: &String| label == NO_RELAY || label.starts_with(BEFORE_A_HOST);
    assert!(!settings.iter().any(speaks_of_it), "{settings:?}");
}

#[test]
fn the_settings_begin_with_the_host_in_the_letters_of_the_line() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    is_open_to_others(&mut others);
    others.saves_the_lines(("set relay wss://Relay.example.org", Some(NAME_OF_THE_RELAY)));
    others.open_the_list();
    assert_that_the_settings_begin_with(["중계 서버 Relay.example.org", IS_ON], &mut others);
    assert!(!others.panel_shows(NO_RELAY));
}

#[test]
fn the_same_host_in_other_letters_is_shown_in_those_of_the_last_line() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    others.names_the_relay(NAME_OF_THE_RELAY);
    others.open_the_list();
    others.saves_the_lines(("set relay Relay.Example.org", Some(NAME_OF_THE_RELAY)));
    assert_that_the_settings_begin_with(["중계 서버 Relay.Example.org", IS_OFF], &mut others);
}

fn is_the_default_in_force(others: &WorldWithOthers) -> bool {
    let log = others.world.log_of_the_configuration();
    let mut came_into_force = log.lines().filter(|line| line.contains("is in force"));
    let last = came_into_force.next_back();
    last.is_some_and(|line| line.contains("the default configuration"))
}

#[test]
fn the_default_configuration_shows_the_relay_that_the_person_named_last() {
    let chosen: fn(&mut WorldWithOthers) = WorldWithOthers::chooses_the_default_configuration;
    let without_a_file: fn(&mut WorldWithOthers) = |others| {
        fs::remove_file(others.world.folder.join(".config/hanji/hanjirc")).unwrap();
    };
    let by_the_argument: fn(&mut WorldWithOthers) =
        WorldWithOthers::start_the_app_again_with_the_default_configuration;
    for comes_into_force in [chosen, without_a_file, by_the_argument] {
        let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
        others.names_the_relay(NAME_OF_THE_RELAY);
        assert!(!is_the_default_in_force(&others));
        comes_into_force(&mut others);
        others.wait_until("the default configuration", is_the_default_in_force);
        others.open_the_list();
        assert_that_the_settings_begin_with([THE_RELAY, IS_OFF], &mut others);
    }
}

#[test]
fn a_computer_without_keys_and_one_without_its_holder_show_the_relay() {
    let has_no_keys: fn(&mut WorldWithOthers) = |others| {
        others.trust.keys = OwnKeys::NotMade;
        others.trust.tell_everything();
    };
    let has_no_holder: fn(&mut WorldWithOthers) = |others| others.trust.end();
    for is_alone in [has_no_keys, has_no_holder] {
        let mut others = WorldWithOthers::of(&[]);
        is_alone(&mut others);
        others.steps(3);
        others.open_the_list();
        assert_eq!(settings_of_this_computer(&mut others)[0], THE_RELAY);
    }
}

#[test]
fn a_click_on_the_relay_changes_nothing() {
    let mut others = WorldWithOthers::of(&[]);
    others.open_the_list();
    let before = others.panel();
    let mut elements = others.world.elements().iter();
    let shown = elements.find(|element| element.label == THE_RELAY).unwrap();
    let on_the_relay = Point {
        x: shown.area.x + shown.area.width / 2.0,
        y: shown.area.y + shown.area.height / 2.0,
    };
    others.world.click(1, (on_the_relay, &[]));
    others.press(THE_RELAY);
    others.steps(5);
    assert_eq!(others.panel(), before);
}

#[test]
fn the_open_list_follows_the_relay_that_is_named() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    others.open_the_list();
    assert_that_the_settings_begin_with([THE_RELAY, IS_ON], &mut others);
    others.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    assert_that_the_settings_begin_with(["중계 서버 other.example.org", IS_ON], &mut others);
    others.names_no_relay();
    assert_that_the_settings_begin_with([NO_RELAY, IS_ON], &mut others);
    others.names_the_relay(NAME_OF_THE_RELAY);
    assert_that_the_settings_begin_with([THE_RELAY, IS_ON], &mut others);
    assert!(!others.panel_shows(NO_RELAY));
}

#[test]
fn a_missing_relay_is_told_while_this_computer_is_open_and_gone_once_it_is_not() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    others.saves_the_lines(("", None));
    others.open_the_list();
    assert_that_the_settings_begin_with([NO_RELAY, IS_ON], &mut others);
    others.press("끄기");
    others.act_until_done();
    assert_that_no_relay_is_spoken_of(&mut others);
}

#[test]
fn a_missing_relay_is_told_from_a_removal_of_this_computer_on() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK, LAPTOP]);
    others.open_the_list();
    assert_that_no_relay_is_spoken_of(&mut others);
    others.press_beside(LAPTOP, "관리");
    others.press("내 기기에서 제거");
    others.press("제거");
    others.act_until_done();
    the_last_act_waits_as_the_removal_of(others.device(LAPTOP), &mut others);
    assert_eq!(settings_of_this_computer(&mut others)[0], NO_RELAY);
    assert!(others.panel_shows(IS_OFF));
}

#[test]
fn a_removal_that_another_computer_signed_wants_no_relay_here() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK, LAPTOP]);
    let laptop = others.device(LAPTOP);
    others.states(AT_WORK, remove(laptop));
    let record = others.trust.personal.as_ref().unwrap();
    let removal = record.statements().last().unwrap().identity();
    others.trust.removals = vec![OpenRemoval {
        statement: StatementIdentity(*removal.bytes()),
        ..open_removal(laptop, vec![others.trust.own.id()])
    }];
    others.trust.tell_everything();
    others.steps(2);
    others.open_the_list();
    assert!(!others.panel_shows(NO_RELAY));
}

#[test]
fn the_text_for_an_older_holder_goes_when_the_newer_one_takes_over() {
    let mut holder = holder_of_the_version_before();
    holder.answers_a_handover_with = Reason::Busy;
    let mut others = WorldWithOthers::beside(holder, &[AT_WORK]);
    others.world.put_the_program("hanji-holder");
    others.write_the_lines_of_the_user(NAMES_THE_RELAY);
    others.start_the_app_again();
    others.open_the_list();
    assert_that_the_settings_begin_with([HOLDER_IS_OLDER, IS_OFF], &mut others);
    assert!(!others.panel_shows(THE_RELAY));

    others.world.holder.spoken = SPOKEN;
    others.world.holder.answers_a_handover_with = Reason::HandedOver;
    others.time_passes(Duration::from_secs(20));
    others.wait_until("the relay at the newer holder", |others| {
        !others
            .told_relays_that_differ_from_the_one_before()
            .is_empty()
    });
    others.steps(3);
    assert_that_the_settings_begin_with([THE_RELAY, IS_OFF], &mut others);
    assert!(!others.panel_shows(HOLDER_IS_OLDER));
    others.press("코드 입력");
    assert!(others.panel_shows("참여"));
    let shown = others.world.session.shown_computer();
    assert_eq!(shown, Chosen::ThisComputer);
}
