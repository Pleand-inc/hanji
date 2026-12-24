#![cfg(test)]

use std::time::Duration;

use hanji_channel::EndReason;

use super::far_computer::Answering;
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::world::row_of;

const UNTIL_THE_NEXT_CHANNEL_IS_ASKED_FOR: Duration = Duration::from_secs(86_341);
const UNTIL_THE_DAY_IS_OVER: Duration = Duration::from_mins(1);
const AFTER_A_DAY: &str = "하루 뒤의 화면";
const NOT_LET_IN: &str = "회사 맥을 열 수 있는 기기 목록에 이 컴퓨터가 없어요. 회사 맥을 쓰는 사람이 이 컴퓨터를 추가할 수 있어요";
const MOST_KEYS_WHILE_THE_CHANNEL_CHANGES: usize = 2_000;

fn is_lost(others: &WorldWithOthers) -> bool {
    others.world.session.app.scene.terminals[0].is_lost
}

fn went_over(others: &WorldWithOthers) -> bool {
    let computer = others.computer(AT_WORK);
    computer.count_of_the_openings == 2 && computer.ended == [EndReason::HandedOver]
}

fn is_nearly_a_day_old() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.time_passes_while_every_end_is_heard(UNTIL_THE_NEXT_CHANNEL_IS_ASKED_FOR);
    others
}

#[test]
fn each_key_that_is_typed_while_a_day_ends_arrives_once_and_in_order() {
    let mut others = is_nearly_a_day_old();
    let mut typed = String::new();
    let mut letters = ["a", "b", "c", "e", "g"].into_iter().cycle();
    while !went_over(&others) {
        assert!(typed.len() < MOST_KEYS_WHILE_THE_CHANNEL_CHANGES);
        let letter = letters.next().unwrap();
        others.world.type_text(letter);
        typed.push_str(letter);
        others.steps(3);
        assert_eq!(others.world.notice(), None);
        assert!(!is_lost(&others));
    }
    others.world.type_text("k");
    typed.push('k');
    others.wait_until("the last key", |others| {
        others.computer(AT_WORK).holder.typed_into(10).len() >= typed.len()
    });
    let arrived = others.computer(AT_WORK).holder.typed_into(10);
    assert_eq!(String::from_utf8(arrived).unwrap(), typed);
}

#[test]
fn the_channel_after_a_day_opens_by_itself_and_shows_the_present_screen() {
    let mut others = is_nearly_a_day_old();
    let screen = others.world.screen_of(10, vec![row_of(AFTER_A_DAY)]);
    others.computer_mut(AT_WORK).holder.screens = vec![screen];
    others.wait_until("the channel after a day", went_over);
    others.wait_until("the present screen", |others| {
        others
            .world
            .rows_shown(0)
            .iter()
            .any(|row| row == AFTER_A_DAY)
    });
    assert!(!is_lost(&others));
    assert_eq!(others.world.notice(), None);
}

#[test]
fn a_day_ends_in_a_cut_until_the_computer_lets_this_one_in_again() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.computer_mut(AT_WORK).answering = Answering::RefusesAsNotLetIn;
    others.time_passes_while_every_end_is_heard(UNTIL_THE_NEXT_CHANNEL_IS_ASKED_FOR);
    others.world.type_text("a");
    others.wait_until("a key in the channel that still holds", |others| {
        others.computer(AT_WORK).holder.typed_into(10) == b"a"
    });
    assert!(!is_lost(&others));
    others.time_passes_while_every_end_is_heard(UNTIL_THE_DAY_IS_OVER);
    others.wait_for_the_notice(NOT_LET_IN);
    assert!(is_lost(&others));
    assert_eq!(others.computer(AT_WORK).ended, [EndReason::Age]);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);

    others.computer_mut(AT_WORK).answering = Answering::Opens;
    others.wait_until("a channel that nobody asked for", |others| {
        others.computer(AT_WORK).count_of_the_openings == 2 && !is_lost(others)
    });
    assert_eq!(others.world.notice(), None);
}
