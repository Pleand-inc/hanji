#![cfg(test)]

use std::time::Duration;

use hanji_app::others::why_not::text_since;
use hanji_channel::EndReason;
use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::closing::Reason;
use hanji_protocol::trust::FromApp;
use hanji_protocol::viewer::FromViewer;

use super::far_computer::Answering;
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::{ENTER, command, named, with};

const JUST_CUT: &str = "회사 맥과 방금 연결이 끊겼어요. 다시 연결하고 있어요";
const CUT_THREE_MINUTES_AGO: &str = "회사 맥과 3분 전에 연결이 끊겼어요. 다시 연결하고 있어요";
const CONNECT_AGAIN: &str = "지금 다시 연결";
const INPUT_WAS_DROPPED: &str =
    "연결이 끊긴 동안 입력한 내용은 전달되지 않았어요. 화면을 확인하고 다시 입력해 주세요";
const INPUT_MAY_BE_LOST: &str = "마지막에 입력한 내용이 전달되지 않았을 수 있어요";

fn is_lost(others: &WorldWithOthers) -> bool {
    let terminals = &others.world.session.app.scene.terminals;
    terminals.iter().all(|terminal| terminal.is_lost)
}

fn attached() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others
}

fn cut() -> WorldWithOthers {
    let mut others = attached();
    is_cut(&mut others);
    others
}

fn is_cut(others: &mut WorldWithOthers) {
    others.relay.is_away = true;
    others.cut_every_connection();
    others.wait_for_the_notice(JUST_CUT);
}

fn comes_back(others: &mut WorldWithOthers) {
    others.relay.is_away = false;
    others.open_the_list();
    others.press_beside(AT_WORK, CONNECT_AGAIN);
    others.press("닫기");
    others.wait_until("the present rows", |others| !is_lost(others));
}

fn typed(others: &WorldWithOthers) -> Vec<u8> {
    others.computer(AT_WORK).holder.typed_into(10)
}

fn asks_about_the_dropped_input(others: &WorldWithOthers) -> bool {
    let labels = others.world.last_elements();
    [INPUT_WAS_DROPPED, "계속 입력"]
        .iter()
        .all(|text| labels.iter().any(|label| label == text))
}

#[test]
fn a_cut_is_told_with_its_time_until_the_channel_is_open_again() {
    let mut others = cut();
    assert!(is_lost(&others));
    others.time_passes(Duration::from_mins(3));
    others.wait_for_the_notice(CUT_THREE_MINUTES_AGO);
    comes_back(&mut others);
    assert!(others.trust.heard.contains(&FromApp::ConnectAgain));
    assert_eq!(others.world.notice(), None);
    others.open_the_list();
    assert!(!others.panel_shows(CONNECT_AGAIN));
}

#[test]
fn the_time_since_a_cut_is_told_in_whole_minutes_and_from_an_hour_on_in_whole_hours() {
    let cases = [
        (Duration::from_secs(59), JUST_CUT),
        (
            Duration::from_mins(119),
            "회사 맥과 1시간 전에 연결이 끊겼어요. 다시 연결하고 있어요",
        ),
    ];
    for (since, text) in cases {
        let milliseconds = u64::try_from(since.as_millis()).unwrap();
        assert_eq!(text_since(AT_WORK, milliseconds), text);
    }
}

#[test]
fn a_cut_channel_opens_again_by_itself_and_shows_the_tab_of_before() {
    let mut others = attached();
    others.puts_a_screen(AT_WORK, (20, &["둘째"]));
    others.world.press(command("2"));
    others.wait_until("the second tab", |others| {
        others.world.shown_tab() == Some(2)
    });
    others.cut_every_connection();
    others.wait_until("another channel", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 2 && !is_lost(others)
    });
    assert_eq!(others.world.shown_tab(), Some(2));
    assert_eq!(others.world.notice(), None);
}

#[test]
fn input_without_an_acknowledgement_is_not_sent_again() {
    let mut others = attached();
    others.computer_mut(AT_WORK).is_deaf = true;
    others.world.type_text("a");
    others.steps(5);
    is_cut(&mut others);
    others.computer_mut(AT_WORK).is_deaf = false;
    comes_back(&mut others);
    others.wait_for_the_notice(INPUT_MAY_BE_LOST);
    assert_eq!(typed(&others), b"");
}

#[test]
fn a_question_stands_before_what_is_typed_after_a_cut() {
    let mut others = cut();
    others.world.type_text("a");
    comes_back(&mut others);
    others.wait_until("the question", asks_about_the_dropped_input);
    others.world.type_text("b");
    others.world.press(named(ENTER));
    others.steps(20);
    assert_eq!(typed(&others), b"");
    others.world.press(with(named(ENTER), &[Modifier::Command]));
    others.world.type_text("c");
    others.wait_until("a key after the question", |others| {
        !typed(others).is_empty()
    });
    assert_eq!(typed(&others), b"c");
}

#[test]
fn a_paste_during_a_cut_raises_the_question_too() {
    let mut others = cut();
    others.world.press(command("v"));
    comes_back(&mut others);
    others.wait_until("the question", asks_about_the_dropped_input);
    assert_eq!(typed(&others), b"");
}

#[test]
fn a_refused_reconnection_is_told_in_the_place_of_the_time() {
    let mut others = cut();
    others.relay.is_away = false;
    for (answering, text) in [
        (
            Answering::RefusesAsNotLetIn,
            "회사 맥을 열 수 있는 기기 목록에 이 컴퓨터가 없어요. 회사 맥을 쓰는 사람이 이 컴퓨터를 추가할 수 있어요",
        ),
        (
            Answering::RefusesAsNotAMember,
            "회사 맥의 그룹에 이 컴퓨터가 없어서 연결할 수 없어요. 그룹의 기기 목록을 확인해 주세요",
        ),
        (
            Answering::SpeaksAnotherVersion,
            "회사 맥의 hanji가 오래돼서 연결할 수 없어요. 회사 맥의 hanji를 업데이트해 주세요",
        ),
    ] {
        others.computer_mut(AT_WORK).answering = answering;
        others.open_the_list();
        others.press_beside(AT_WORK, CONNECT_AGAIN);
        others.wait_for_the_notice(text);
        assert!(is_lost(&others));
    }
}

#[test]
fn a_reconnection_that_the_relay_refuses_is_told_in_the_place_of_the_time() {
    let mut others = cut();
    others.relay.refuses_with = Some("group not admitted");
    others.relay.is_away = false;
    others.open_the_list();
    others.press_beside(AT_WORK, CONNECT_AGAIN);
    others.wait_for_the_notice(
        "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요",
    );
    assert!(is_lost(&others));
}

#[test]
fn an_end_with_a_reason_is_told_and_opens_nothing_by_itself() {
    let mut others = attached();
    for (count, (reason, text)) in (1..).zip([
        (
            EndReason::TurnedOff,
            "회사 맥에서 다른 기기에서 열기를 껐어요. 그 컴퓨터에서 다시 켜면 열 수 있어요",
        ),
        (
            EndReason::TakenOffTheList,
            "회사 맥에서 이 컴퓨터를 열 수 있는 기기 목록에서 뺐어요. 다시 열려면 회사 맥을 쓰는 사람에게 요청해 주세요",
        ),
        (
            EndReason::NotAMember,
            "회사 맥의 그룹에 이 컴퓨터가 없어서 연결할 수 없어요. 그룹의 기기 목록을 확인해 주세요",
        ),
        (
            EndReason::EndedAtTheComputer,
            "회사 맥에서 이 컴퓨터의 연결을 끊었어요. 다시 열려면 컴퓨터 선택에서 골라 주세요",
        ),
    ]) {
        others.computer_mut(AT_WORK).ends_the_channel_with(reason);
        others.wait_for_the_notice(text);
        others.steps(100);
        assert_eq!(others.computer(AT_WORK).count_of_the_openings, count);
        others.choose(AT_WORK);
        others.wait_until("the channel that was chosen again", |others| !is_lost(others));
    }
}

#[test]
fn a_new_version_of_the_other_holder_takes_the_window_along() {
    let mut others = attached();
    others.world.type_text("a");
    others.wait_until("the first key", |others| typed(others) == b"a");
    let holder = &mut others.computer_mut(AT_WORK).holder;
    let handled = holder.count_of_the_messages;
    holder.close_with(Reason::HandedOver, handled);
    others.world.type_text("b");
    others.wait_until("the key after the handover", |others| {
        assert_eq!(others.world.notice(), None);
        assert!(!is_lost(others));
        typed(others) == b"ab"
    });
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 2);
    assert_eq!(others.computer(AT_WORK).ended, []);
}

#[test]
fn a_request_that_the_other_holder_handled_without_an_answer_is_given_up_at_its_closing() {
    let mut others = attached();
    let asked = |others: &WorldWithOthers| {
        let heard = &others.computer(AT_WORK).holder.heard;
        let changes = heard
            .iter()
            .filter(|message| matches!(message, FromViewer::ChangeTabs(_)));
        changes.count()
    };
    others.world.press_and_let_go(command("t"));
    others.wait_until("the request for a tab", |others| asked(others) == 1);
    let holder = &mut others.computer_mut(AT_WORK).holder;
    let handled = holder.count_of_the_messages;
    holder.close_with(Reason::HandedOver, handled);
    others.wait_until("the new version of the other holder", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 2
    });
    others.steps(20);
    assert_eq!(asked(&others), 1);

    others.world.press_and_let_go(command("t"));
    others.wait_until("the request of the next command", |others| {
        asked(others) == 2
    });
    let log = others.world.log_of_the_configuration();
    assert!(!log.contains("limit-waiting"), "{log}");
}
