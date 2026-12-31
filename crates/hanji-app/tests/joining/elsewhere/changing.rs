#![cfg(test)]

use std::time::Duration;

use hanji_channel::EndReason;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::{Modifier, Told};
use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::LinkNumber;
use hanji_protocol::row::{Cell, Link, Row, Style};
use hanji_protocol::viewer::FromViewer;

use super::far_computer::Answering;
use super::world_with_others::{AT_WORK, LAPTOP, OF_THIS_COMPUTER, WorldWithOthers};
use crate::holder_of_a_test::AnswerToAShow;
use crate::pressed_keys::command;
use crate::world::cell;

const AN_HOUR: Duration = Duration::from_hours(1);
const THE_WINDOW_WAS_CLOSED: [u8; 1] = [17];
const STEPS_UNTIL_THE_APP_HAS_ITS_CHANNEL: usize = 100;

fn asks_for_a_tab(heard: &[FromViewer]) -> bool {
    heard
        .iter()
        .any(|message| matches!(message, FromViewer::ChangeTabs(_)))
}

fn shows_a_row(others: &WorldWithOthers, text: &str) -> bool {
    others.world.rows_shown(0).iter().any(|row| row == text)
}

#[test]
fn the_holder_before_gets_the_keys_until_the_screens_of_the_other_one_are_there() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let at_work = &mut others.computer_mut(AT_WORK).holder;
    at_work.answers_a_show_with = AnswerToAShow::ScreensWithOutput;
    others.world.forget();
    others.choose(AT_WORK);
    others.wait_until("the tabs of the other computer", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 1
    });
    others.steps(20);
    others.world.press(command("t"));
    others.steps(2);
    assert!(asks_for_a_tab(&others.world.holder.heard));
    assert!(!asks_for_a_tab(&others.computer(AT_WORK).holder.heard));
    others.world.type_text("a");
    assert_eq!(others.world.typed(10), "a");
    assert_eq!(others.computer(AT_WORK).holder.typed_into(10), b"");
    assert!(others.world.labels().contains(&"탭 1"));
    assert!(shows_a_row(&others, OF_THIS_COMPUTER));
}

#[test]
fn the_tabs_and_the_rows_of_the_other_computer_come_in_one_frame() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    others.choose(AT_WORK);
    others.wait_until("the rows of the other computer", |others| {
        let labels = others.world.labels();
        let is_of_this_one = labels.contains(&"탭 1");
        let is_of_the_other = labels.contains(&"회사 맥 1");
        assert_ne!(is_of_this_one, is_of_the_other);
        assert_eq!(is_of_this_one, shows_a_row(others, OF_THIS_COMPUTER));
        assert_eq!(is_of_the_other, shows_a_row(others, AT_WORK));
        is_of_the_other
    });
    assert!(others.shows(AT_WORK));
}

#[test]
fn the_app_says_why_a_computer_did_not_open_and_does_not_open_it_later() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    for (answering, text) in [
        (
            Answering::IsNotConnected,
            "회사 맥에 연결할 수 없어요. 컴퓨터가 켜져 있고 로그인되어 있는지, 잠자기 상태가 아닌지, 다른 기기에서 열기가 켜져 있는지 확인해 주세요",
        ),
        (
            Answering::LacksItsDeviceKey,
            "응답한 컴퓨터가 회사 맥인지 확인할 수 없어서 연결하지 않았어요",
        ),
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
        (
            Answering::SpeaksALaterVersion,
            "이 컴퓨터의 hanji가 오래돼서 회사 맥에 연결할 수 없어요. 이 컴퓨터의 hanji를 업데이트해 주세요",
        ),
    ] {
        others.computer_mut(AT_WORK).answering = answering;
        others.choose(AT_WORK);
        others.wait_for_the_notice(text);
    }
    others.computer_mut(AT_WORK).answering = Answering::Opens;
    others.steps(100);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 0);
    assert!(shows_a_row(&others, OF_THIS_COMPUTER));
}

#[test]
fn the_app_says_why_the_relay_did_not_take_this_computer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.relay.refuses_with = Some("group not admitted");
    others.choose(AT_WORK);
    others.wait_for_the_notice(
        "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요",
    );
}

#[test]
fn a_computer_that_the_window_left_has_no_channel() {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP]);
    others.attach_to(AT_WORK);
    others.attach_to(LAPTOP);
    others.wait_until("the end of the channel before", |others| {
        !others.computer(AT_WORK).ended.is_empty()
    });
    assert_eq!(others.computer(AT_WORK).ended, [EndReason::WindowLeft]);
    assert!(others.computer(LAPTOP).has_an_open_channel());
    others.choose_this_computer();
    others.wait_until("this computer", |others| {
        shows_a_row(others, OF_THIS_COMPUTER) && !others.computer(LAPTOP).ended.is_empty()
    });
    others.steps(100);
    for name in [AT_WORK, LAPTOP] {
        assert_eq!(others.computer(name).ended, [EndReason::WindowLeft]);
        assert_eq!(others.computer(name).count_of_the_openings, 1);
        assert_eq!(others.computer(name).holder.tabs.len(), 3);
    }
}

fn gives_the_first_choice_up(hears_that_it_opened_after_the_second_choice: bool) {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP]);
    for name in [AT_WORK, LAPTOP] {
        others.puts_a_screen(name, (10, &[name]));
        let holder = &mut others.computer_mut(name).holder;
        holder.answers_a_first_message = false;
    }
    others.computer_mut(AT_WORK).holds_back_that_it_opened =
        hears_that_it_opened_after_the_second_choice;
    for name in [AT_WORK, LAPTOP] {
        others.choose(name);
        others.wait_until("a channel without tabs", |others| {
            others.computer(name).count_of_the_openings == 1
        });
        others.steps(STEPS_UNTIL_THE_APP_HAS_ITS_CHANNEL);
    }
    others.computer_mut(AT_WORK).holds_back_that_it_opened = false;
    for name in [AT_WORK, LAPTOP] {
        let holder = &mut others.computer_mut(name).holder;
        holder.answers_a_first_message = true;
    }
    others.wait_until("the computer that was chosen last", |others| {
        assert!(!others.shows(AT_WORK));
        others.shows(LAPTOP)
    });
    others.wait_until("the end of the channel of the first one", |others| {
        !others.computer(AT_WORK).has_an_open_channel()
    });
    assert_eq!(others.computer(AT_WORK).ended, [EndReason::WindowLeft]);
    others.steps(100);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);
    assert!(others.shows(LAPTOP));
    assert!(shows_a_row(&others, LAPTOP));
}

#[test]
fn a_choice_before_the_first_one_opened_gives_the_first_one_up() {
    let hears_that_it_opened_after_the_second_choice = false;
    gives_the_first_choice_up(hears_that_it_opened_after_the_second_choice);
}

#[test]
fn a_computer_that_opens_for_a_choice_that_was_given_up_is_left_at_once() {
    let hears_that_it_opened_after_the_second_choice = true;
    gives_the_first_choice_up(hears_that_it_opened_after_the_second_choice);
}

#[test]
fn the_reason_of_a_refused_tab_stays_with_the_computer_that_refused_it() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.world.tell_the_tabs(Vec::new());
    others.world.press_and_let_go(command("t"));
    others.world.holder.refuse_the_last(Refusal::NoMemory);
    others.world.settle();
    let tells_why = |others: &WorldWithOthers| {
        let labels = others.world.last_elements();
        labels.iter().any(|label| label.starts_with("메모리가"))
    };
    others.wait_until("the reason", tells_why);
    others.attach_to(AT_WORK);
    others.choose_this_computer();
    others.wait_until("this computer without a tab", |others| {
        let labels = others.world.last_elements();
        !others.shows(AT_WORK) && labels.iter().any(|label| label == "열린 탭이 없어요")
    });
    assert!(!tells_why(&others));
}

#[test]
fn coming_back_after_the_last_tab_was_closed_opens_no_tab() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.world.tell_the_tabs(Vec::new());
    others.attach_to(AT_WORK);
    others.world.forget_the_messages();
    others.choose_this_computer();
    others.wait_until("this computer without a tab", |others| {
        let labels = others.world.last_elements();
        !others.shows(AT_WORK) && labels.iter().any(|label| label == "열린 탭이 없어요")
    });
    others.steps(100);
    let heard = &others.world.holder.heard;
    assert!(
        !heard
            .iter()
            .any(|message| matches!(message, FromViewer::ChangeTabs(_)))
    );
}

#[test]
fn the_shown_computer_stays_when_the_chosen_one_does_not_open() {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP]);
    others.attach_to(AT_WORK);
    others.computer_mut(LAPTOP).answering = Answering::RefusesAsNotLetIn;
    others.choose(LAPTOP);
    others.wait_for_the_notice(
        "집 맥북을 열 수 있는 기기 목록에 이 컴퓨터가 없어요. 집 맥북을 쓰는 사람이 이 컴퓨터를 추가할 수 있어요",
    );
    assert!(others.shows(AT_WORK));
    others.world.type_text("a");
    others.wait_until("a key at the shown computer", |others| {
        others.computer(AT_WORK).holder.typed_into(10) == b"a"
    });
}

fn is_visible(others: &mut WorldWithOthers, is_visible: bool) {
    others
        .world
        .change_the_window(|window| window.is_visible = is_visible);
}

fn closes_the_window(others: &mut WorldWithOthers) {
    is_visible(others, false);
    others
        .world
        .tell(Told::read(&THE_WINDOW_WAS_CLOSED).unwrap());
}

#[test]
fn a_closed_window_has_no_channel_until_it_is_opened_again() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    closes_the_window(&mut others);
    others.wait_until("the end of the channel", |others| {
        !others.computer(AT_WORK).has_an_open_channel()
    });
    assert_eq!(others.computer(AT_WORK).ended, [EndReason::WindowLeft]);
    others.time_passes(AN_HOUR);
    others.steps(100);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);
    assert_eq!(others.world.notice(), None);
    is_visible(&mut others, true);
    others.wait_until("the channel again", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 2
            && !others.world.session.app.scene.terminals[0].is_lost
    });
    assert!(others.shows(AT_WORK));
    assert!(others.world.labels().contains(&"회사 맥 1"));
}

#[test]
fn a_window_that_is_not_visible_and_was_not_closed_keeps_its_channel() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    is_visible(&mut others, false);
    others.time_passes_while_every_end_is_heard(AN_HOUR);
    others.steps(100);
    is_visible(&mut others, true);
    others.steps(100);
    assert!(others.computer(AT_WORK).has_an_open_channel());
    assert_eq!(others.computer(AT_WORK).ended, []);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);
}

#[test]
fn a_computer_that_had_not_opened_when_the_window_was_closed_is_not_opened() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.choose(AT_WORK);
    others.wait_until("the tabs of the other computer", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 1
    });
    closes_the_window(&mut others);
    others.wait_until("the end of the channel", |others| {
        !others.computer(AT_WORK).has_an_open_channel()
    });
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    is_visible(&mut others, true);
    others.steps(100);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);
    assert!(shows_a_row(&others, OF_THIS_COMPUTER));
}

#[test]
fn the_loss_of_the_own_holder_changes_nothing_while_another_computer_is_shown() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.world.end_the_holder();
    others.trust.end();
    others.steps(20);
    assert_eq!(others.world.notice(), None);
    assert!(!others.world.session.app.scene.terminals[0].is_lost);
    assert!(shows_a_row(&others, AT_WORK));
    others.world.type_text("a");
    others.wait_until("a key at the other computer", |others| {
        others.computer(AT_WORK).holder.typed_into(10) == b"a"
    });
}

fn row_with_a_link(address: &str) -> Row {
    let mut row = Row::default();
    let style = Style {
        link: Some(LinkNumber(1)),
        ..Style::default()
    };
    for letter in "run.command".chars() {
        row.add(Cell::OneCell(letter), style);
    }
    row.links.push(Link {
        number: LinkNumber(1),
        address: address.to_owned(),
    });
    row
}

#[test]
fn a_file_without_a_host_is_one_of_the_computer_that_is_shown() {
    for address in [
        "file:///Users/ada/run.command",
        "file://localhost/Users/ada/run.command",
    ] {
        let mut others = WorldWithOthers::of(&[AT_WORK]);
        others.attach_to(AT_WORK);
        let screen = others.world.screen_of(10, vec![row_with_a_link(address)]);
        others.computer_mut(AT_WORK).holder.show(screen);
        others.wait_until("the link", |others| shows_a_row(others, "run.command"));
        others.world.move_to((cell(3, 0), &[Modifier::Command]));
        others.world.click(1, (cell(3, 0), &[Modifier::Command]));
        let opens = |order: &Order| matches!(order, Order::Open { .. } | Order::ShowInTheFinder(_));
        assert!(!others.world.orders.iter().any(opens), "{address}");
        assert_eq!(
            others.world.notice(),
            Some("다른 컴퓨터의 파일이라 열 수 없어요"),
            "{address}"
        );
    }
}
