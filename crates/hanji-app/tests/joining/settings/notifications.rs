#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::{Allowed, Told};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::terminal::Status;
use hanji_protocol::viewer::{FromViewer, Looking};

use super::shown::{
    choose_in, chosen_in, opened_with, press_the_key_of_the_settings, shown_in, started_with,
};
use crate::attention::that_is;
use crate::pressed_keys::{ESCAPE, named};
use crate::world::{World, tabs};

const NAME: &str = "알림";
const TURN_IT_ON: &str = "시스템 설정의 알림에서 hanji를 켜 주세요";
const A_MINUTE: u64 = 60_000;

type Shown = (Vec<String>, Option<String>);

fn shown_with_its_switch(world: &World) -> Shown {
    (shown_in(world, NAME), chosen_in(world, NAME))
}

fn a_switch_that_is_on_beside(words: &[&str]) -> Shown {
    let words = words.iter().map(|word| (*word).to_owned());
    (words.collect(), Some("켬".to_owned()))
}

fn no_switch_beside(words: &str) -> Shown {
    (vec![words.to_owned()], None)
}

fn open_while_macos(allows: Allowed, files: &[(&str, &str)]) -> World {
    let mut world = started_with(tabs(2), files);
    world.macos.allows = allows;
    press_the_key_of_the_settings(&mut world);
    world
}

fn told_to_look(world: &World) -> Vec<(Option<u64>, bool)> {
    let heard = world.holder.heard.iter();
    heard
        .filter_map(|message| {
            if let FromViewer::Looking(Looking { tab, is_in_front }) = message {
                Some((tab.map(|TabNumber(number)| number), *is_in_front))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_holder_hears_that_nobody_looks_while_the_settings_are_open() {
    let mut world = started_with(tabs(1), &[]);
    press_the_key_of_the_settings(&mut world);
    world.press_and_let_go(named(ESCAPE));
    assert_eq!(told_to_look(&world), [(Some(1), false), (Some(1), true)]);
}

#[test]
fn the_shown_tab_calls_under_the_settings_and_keeps_its_mark() {
    let mut world = opened_with(tabs(1), &[]);
    world.wait(A_MINUTE);
    world.report(10, that_is(Status::Done));
    world.wait(A_MINUTE);
    assert_eq!(world.macos.texts(), [("탭 1", "완료")]);
    assert!(world.labels().contains(&"탭 1, 완료"));
}

#[test]
fn a_refused_permission_is_told_in_the_row_before_who_set_the_option() {
    let free = open_while_macos(Allowed::Nothing, &[]);
    assert_eq!(
        shown_with_its_switch(&free),
        a_switch_that_is_on_beside(&[TURN_IT_ON])
    );

    let on = [("init.scm", "(set-options! :notifications #t)")];
    let set_by_a_file = open_while_macos(Allowed::Nothing, &on);
    assert_eq!(
        shown_with_its_switch(&set_by_a_file),
        no_switch_beside(TURN_IT_ON)
    );

    let mut by_default = open_while_macos(Allowed::Nothing, &on);
    by_default.tell(Told::Chosen(MenuItem::UseTheDefaultConfiguration.number()));
    assert_eq!(
        shown_with_its_switch(&by_default),
        no_switch_beside(TURN_IT_ON)
    );
}

#[test]
fn a_person_who_did_not_answer_gets_no_sentence_before_and_after_a_tab_called() {
    let mut world = open_while_macos(Allowed::NotDecided, &[]);
    assert_eq!(
        shown_with_its_switch(&world),
        a_switch_that_is_on_beside(&[])
    );
    world.report(20, that_is(Status::Error));
    assert_eq!(world.macos.count_of_the_requests, 1);
    assert_eq!(
        shown_with_its_switch(&world),
        a_switch_that_is_on_beside(&[])
    );
}

#[test]
fn a_refusal_is_not_told_while_the_option_is_off() {
    let off = [("init.scm", "(set-options! :notifications #f)")];
    let world = open_while_macos(Allowed::Nothing, &off);
    assert_eq!(
        shown_with_its_switch(&world),
        no_switch_beside("init.scm에서 정한 값이에요: 끔")
    );
}

#[test]
fn a_window_that_comes_back_to_the_front_shows_what_macos_allows_by_then() {
    let mut world = open_while_macos(Allowed::Nothing, &[]);
    world.change_the_window(|window| window.is_active = false);
    world.macos.allows = Allowed::NotificationsAndMarks;
    world.change_the_window(|window| window.is_active = true);
    assert_eq!(
        shown_with_its_switch(&world),
        a_switch_that_is_on_beside(&[])
    );
}

#[test]
fn the_choice_in_the_row_ends_the_calls_and_a_later_tab_calls_again() {
    let mut world = opened_with(tabs(4), &[]);
    for terminal in [20, 30] {
        world.report(terminal, that_is(Status::Done));
    }
    choose_in(&mut world, NAME, "끔");
    assert_eq!(world.macos.texts(), [("", ""); 0]);
    assert_eq!(world.macos.mark, 0);
    choose_in(&mut world, NAME, "켬");
    world.report(40, that_is(Status::Done));
    assert_eq!(world.macos.texts(), [("탭 4", "완료")]);
}
