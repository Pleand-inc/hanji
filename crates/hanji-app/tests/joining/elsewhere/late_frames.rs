#![cfg(test)]

use std::collections::VecDeque;
use std::time::Duration;

use hanji_channel::Envelope;

use super::clocks_of_a_test::milliseconds;
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::control;

const JUST_CUT: &str = "회사 맥과 방금 연결이 끊겼어요. 다시 연결하고 있어요";
const LATE_SCREEN: &str = "늦은 화면";
const OUTPUT_ON_THE_WAY: [&str; 3] = ["출력 1", "출력 2", "출력 3"];
const PRESENT_SCREEN: &str = "지금 화면";
const A_SECOND: Duration = Duration::from_secs(1);
const TEN_SECONDS: Duration = Duration::from_secs(10);
const FORTY_SECONDS: Duration = Duration::from_secs(40);
const LONGER_THAN_THE_TEST: Duration = Duration::from_hours(1);
const MILLISECONDS_UNTIL_THE_CUT: u64 = 45_000;

#[derive(Default)]
pub struct LateFrames {
    pub by: Duration,
    on_the_way: VecDeque<(u64, Envelope)>,
}

impl LateFrames {
    pub fn pass(&mut self, sent: Vec<Envelope>) -> Vec<Envelope> {
        let now = milliseconds();
        let arrive_at = now + u64::try_from(self.by.as_millis()).unwrap();
        self.on_the_way
            .extend(sent.into_iter().map(|envelope| (arrive_at, envelope)));
        let mut arrived = Vec::new();
        while let Some((_, envelope)) = self.on_the_way.pop_front_if(|(at, _)| *at <= now) {
            arrived.push(envelope);
        }
        arrived
    }
}

fn is_lost(others: &WorldWithOthers) -> bool {
    others.world.session.app.scene.terminals[0].is_lost
}

fn shows_the_late_screen(others: &WorldWithOthers) -> bool {
    others
        .world
        .rows_shown(0)
        .iter()
        .any(|row| row == LATE_SCREEN)
}

fn attached_and_quiet() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.wait_until_nobody_talks();
    others
}

fn stays_as_it_is_until(earliest_cut: u64, others: &mut WorldWithOthers) {
    while milliseconds() < earliest_cut {
        assert!(!is_lost(others));
        assert_eq!(others.world.notice(), None);
        others.time_passes_at_a_relay_that_answers(A_SECOND);
    }
}

fn is_cut_by(latest_cut: u64, others: &mut WorldWithOthers) {
    while !is_lost(others) {
        let began = milliseconds();
        others.time_passes_at_a_relay_that_answers(A_SECOND / 4);
        assert!(is_lost(others) || began < latest_cut);
    }
    others.wait_for_the_notice(JUST_CUT);
    assert_eq!(others.relay.count_of_the_guests, 1);
}

#[test]
fn a_connection_is_cut_45_seconds_after_the_first_late_frame_although_frames_arrive() {
    let mut others = attached_and_quiet();
    others.every_frame_is_late_by(FORTY_SECONDS);
    let before = milliseconds();
    others.world.type_text("a");
    others.steps(2);
    let after = milliseconds();
    others.puts_a_screen(AT_WORK, (10, &[LATE_SCREEN]));
    stays_as_it_is_until(before + MILLISECONDS_UNTIL_THE_CUT, &mut others);
    assert!(shows_the_late_screen(&others));
    is_cut_by(after + MILLISECONDS_UNTIL_THE_CUT, &mut others);
}

fn notes_the_first_row(others: &WorldWithOthers, shown: &mut Vec<String>) {
    let row = others.world.rows_shown(0).swap_remove(0);
    if shown.last() != Some(&row) {
        shown.push(row);
    }
}

#[test]
fn the_output_on_the_way_is_shown_in_its_order_and_before_the_present_screen() {
    let mut others = attached_and_quiet();
    let mut shown = Vec::new();
    notes_the_first_row(&others, &mut shown);
    others.every_frame_is_late_by(TEN_SECONDS);
    others.world.press_and_let_go(control("c"));
    for text in OUTPUT_ON_THE_WAY {
        others.puts_a_screen(AT_WORK, (10, &[text]));
        others.time_passes_at_a_relay_that_answers(A_SECOND);
        notes_the_first_row(&others, &mut shown);
    }
    let mut is_interrupted = false;
    while shown.last().is_none_or(|row| row != PRESENT_SCREEN) {
        if !is_interrupted && others.computer(AT_WORK).holder.typed_into(10) == b"\x03" {
            is_interrupted = true;
            others.puts_a_screen(AT_WORK, (10, &[PRESENT_SCREEN]));
        }
        others.time_passes_at_a_relay_that_answers(A_SECOND / 4);
        notes_the_first_row(&others, &mut shown);
        assert!(!is_lost(&others), "{shown:?}");
    }
    let expected = [AT_WORK]
        .into_iter()
        .chain(OUTPUT_ON_THE_WAY)
        .chain([PRESENT_SCREEN]);
    assert_eq!(shown, expected.collect::<Vec<_>>());
}

#[test]
fn a_relay_that_holds_every_frame_back_does_not_leave_the_old_screen_as_the_present_one() {
    let mut others = attached_and_quiet();
    others.every_frame_is_late_by(LONGER_THAN_THE_TEST);
    let last_said_at = others.last_said_to_the_app_at;
    let after = milliseconds();
    stays_as_it_is_until(last_said_at + MILLISECONDS_UNTIL_THE_CUT, &mut others);
    is_cut_by(after + MILLISECONDS_UNTIL_THE_CUT, &mut others);
}
