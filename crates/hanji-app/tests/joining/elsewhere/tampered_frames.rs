#![cfg(test)]

use std::time::Duration;

use hanji_channel::{EndReason, Envelope};
use hanji_configuration::pipe::told::Told;

use super::tampering::{Change, Direction};
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::{ENTER, letter, named};

const JUST_CUT: &str = "회사 맥과 방금 연결이 끊겼어요. 다시 연결하고 있어요";
const INPUT_MAY_BE_LOST: &str = "마지막에 입력한 내용이 전달되지 않았을 수 있어요";
const ON_THE_CHANGED_SCREEN: &str = "changed on the way";
const FEWER_THAN_THE_SECONDS_OF_SILENCE: Duration = Duration::from_secs(20);
const LEEWAY: Duration = Duration::from_millis(100);
const LONGEST_OPENING: Duration = Duration::from_secs(5);
const PARTS_OF_A_WAIT: u32 = 4;
const LONGEST_PART: Duration = Duration::from_secs(12);

fn attached_and_quiet() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.wait_until_nobody_talks();
    others
}

fn is_lost(others: &WorldWithOthers) -> bool {
    others.world.session.app.scene.terminals[0].is_lost
}

fn typed(others: &WorldWithOthers) -> Vec<u8> {
    others.computer(AT_WORK).holder.typed_into(10)
}

fn opens_again_by_itself(others: &mut WorldWithOthers, count: usize) {
    others.wait_for_the_notice(JUST_CUT);
    others.wait_until("the next channel", |others| {
        others.computer(AT_WORK).count_of_the_openings == count && !is_lost(others)
    });
}

fn after_a_change_of_input(change: Change, keys: &[&str]) -> WorldWithOthers {
    let mut others = attached_and_quiet();
    let changes = &mut others.tampering.of_the_next_frame;
    changes.insert(Direction::Input, change);
    for key in keys {
        others.world.type_text(key);
        others.steps(2);
    }
    opens_again_by_itself(&mut others, 2);
    others.steps(100);
    assert_eq!(
        others.computer(AT_WORK).ended,
        [EndReason::FrameNotAuthentic]
    );
    others
}

#[test]
fn a_changed_or_cut_frame_of_output_is_not_shown_and_another_channel_opens() {
    for change in [Change::OneBitIsChanged, Change::TheLastByteIsLeftOut] {
        let mut others = attached_and_quiet();
        let changes = &mut others.tampering.of_the_next_frame;
        changes.insert(Direction::Output, change);
        others.puts_a_screen(AT_WORK, (10, &[ON_THE_CHANGED_SCREEN]));
        others.wait_until("the end of the channel", |others| {
            let rows = others.world.rows_shown(0);
            assert!(!rows.iter().any(|row| row == ON_THE_CHANGED_SCREEN));
            is_lost(others)
        });
        opens_again_by_itself(&mut others, 2);
        assert_eq!(
            others.computer(AT_WORK).ended,
            [EndReason::FrameNotAuthentic]
        );
    }
}

fn waits_with_every_channel_tampered(direction: Direction) {
    let mut others = attached_and_quiet();
    let tampering = &mut others.tampering;
    tampering.of_the_first_frame_of_every_channel = Some(direction);
    let changes = &mut tampering.of_the_next_frame;
    changes.insert(Direction::Input, Change::OneBitIsChanged);
    others.world.type_text("a");
    for (count, longest) in (1..).zip([1, 2, 4, 8, 16, 32, 60].map(Duration::from_secs)) {
        others.wait_until("the end of the channel", |others| {
            others.computer(AT_WORK).ended.len() == count
        });
        let ended_at = others.world.now;
        let part = (longest / PARTS_OF_A_WAIT).min(LONGEST_PART);
        let has_opened =
            |others: &WorldWithOthers| others.computer(AT_WORK).count_of_the_openings > count;
        while !has_opened(&others) {
            let waited = others.world.now - ended_at;
            assert!(waited < longest + part + LONGEST_OPENING, "{longest:?}");
            others.wait_until("another channel or the end of the talk", |others| {
                has_opened(others) || others.nobody_talks()
            });
            if !has_opened(&others) {
                others.time_passes_while_every_end_is_heard(part);
            }
        }
        let waited = others.world.now - ended_at;
        assert!(waited + LEEWAY >= longest / 2, "{waited:?} of {longest:?}");
        let notice = others.world.notice().unwrap_or_default();
        assert!(notice.starts_with("회사 맥과 "), "{notice}");
        assert!(
            notice.ends_with("연결이 끊겼어요. 다시 연결하고 있어요"),
            "{notice}"
        );
    }
}

#[test]
fn the_waits_grow_to_a_minute_while_the_first_frame_of_input_of_every_channel_is_changed() {
    waits_with_every_channel_tampered(Direction::Input);
}

#[test]
fn the_waits_grow_to_a_minute_while_the_first_frame_of_output_of_every_channel_is_changed() {
    waits_with_every_channel_tampered(Direction::Output);
}

#[test]
fn a_command_whose_frame_was_changed_is_not_sent_again_and_said_to_be_lost() {
    let mut others = attached_and_quiet();
    let changes = &mut others.tampering.of_the_next_frame;
    changes.insert(Direction::Input, Change::OneBitIsChanged);
    let command = [letter("l"), letter("s"), named(ENTER)].map(Told::Key);
    others.world.tell_at_once(command.to_vec());
    opens_again_by_itself(&mut others, 2);
    others.wait_for_the_notice(INPUT_MAY_BE_LOST);
    others.steps(100);
    assert_eq!(typed(&others), b"");
    assert_eq!(
        others.computer(AT_WORK).ended,
        [EndReason::FrameNotAuthentic]
    );
}

#[test]
fn no_byte_of_a_changed_frame_of_input_reaches_the_terminal_and_another_channel_opens() {
    let others = after_a_change_of_input(Change::OneBitIsChanged, &["a"]);
    assert_eq!(typed(&others), b"");
}

#[test]
fn a_repeated_frame_of_input_reaches_the_terminal_once_and_another_channel_opens() {
    let others = after_a_change_of_input(Change::ComesTwice, &["a"]);
    assert_eq!(typed(&others), b"a");
}

#[test]
fn a_frame_before_the_one_sent_first_reaches_no_terminal_and_another_channel_opens() {
    for change in [Change::ComesAfterTheNextOne, Change::IsLeftOut] {
        let others = after_a_change_of_input(change, &["a", "b"]);
        assert_eq!(typed(&others), b"");
    }
}

#[test]
fn a_viewer_of_a_holder_that_was_started_again_opens_another_channel_before_the_silence() {
    let mut others = attached_and_quiet();
    others.computer_mut(AT_WORK).loses_its_line();
    let began = others.world.now;
    others.world.type_text("a");
    opens_again_by_itself(&mut others, 2);
    assert!(others.world.now - began < FEWER_THAN_THE_SECONDS_OF_SILENCE);
}

#[test]
fn what_the_relay_claims_about_the_end_of_a_channel_is_taken_as_a_cut() {
    let mut others = attached_and_quiet();
    let at_work = others.device(AT_WORK);
    others.relay.says(&Envelope::NotConnected(at_work));
    opens_again_by_itself(&mut others, 2);
    for (count, words) in (3..).zip(["turned off", "ended at the computer"]) {
        others.relay.closes_the_member_with(words);
        opens_again_by_itself(&mut others, count);
    }
    assert_eq!(others.world.notice(), None);
}
