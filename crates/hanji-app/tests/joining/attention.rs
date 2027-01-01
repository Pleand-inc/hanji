#![cfg(test)]

use hanji_configuration::pipe::order::{Act, Notification, Order};
use hanji_configuration::pipe::told::{Allowed, Told, WindowState};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{BlockedBy, End, State, Status, StatusRecord, Terminal};

use crate::configurations::{save, that_reads_again};
use crate::holder_of_a_test::{HolderOfATest, terminal};
use crate::pressed_keys::command;
use crate::world::{World, row_of_the_list, tab, tabs, with_a_drawer};

const A_MINUTE: u64 = 60_000;
const UNTIL_A_TAB_IS_LOOKED_AT: u64 = 1_000;
const NOTHING: [(&str, &str); 0] = [];
const TURNED_OFF: &str = "(set-options! :notifications #f)";
const TURNED_ON: &str = "(set-options! :notifications #t)";
const OPENS_A_MENU: &str = r#"
(define-command 'offer (lambda () (show-menu (list (list "탭 닫기" 'close-shown)))))
(bind-key "cmd+o" 'offer)"#;

pub fn that_is(status: Status) -> StatusRecord {
    StatusRecord {
        status,
        ..World::record()
    }
}

pub fn blocked_by(kind: BlockedBy) -> StatusRecord {
    StatusRecord {
        kind: Some(kind),
        ..that_is(Status::Blocked)
    }
}

pub fn permission() -> StatusRecord {
    blocked_by(BlockedBy::Permission)
}

fn question() -> StatusRecord {
    blocked_by(BlockedBy::Question)
}

pub fn ended_with(number: u64, record: StatusRecord) -> Terminal {
    Terminal {
        records: vec![record],
        ..terminal(number, State::Ended(End::Status(0)))
    }
}

fn look_at_the_tab(world: &mut World, key: &str) {
    world.press_and_let_go(command(key));
    world.wait(UNTIL_A_TAB_IS_LOOKED_AT);
}

fn while_macos(allows: Allowed, tabs: Vec<Tab>) -> World {
    let mut world = World::of(tabs);
    world.macos.allows = allows;
    world
}

fn the_person_answers(world: &mut World, allows: Allowed) {
    world.macos.allows = allows;
    world.tell(Told::WhatMacosAllows(allows));
}

pub fn click_the_notification(world: &mut World) {
    let number = world.macos.notifications[0].number;
    world.tell(Told::TheNotificationWasClicked(number));
}

#[test]
fn each_status_that_asks_calls_with_its_own_words() {
    let mut world = World::of(tabs(7));
    let reports = [
        permission(),
        question(),
        blocked_by(BlockedBy::Auth),
        that_is(Status::Blocked),
        that_is(Status::Error),
        that_is(Status::Done),
    ];
    for (terminal, report) in (2..).map(|tab| tab * 10).zip(reports) {
        world.report(terminal, that_is(Status::Working));
        world.report(terminal, report);
    }
    assert_eq!(
        world.macos.texts(),
        [
            ("탭 2", "허락 필요"),
            ("탭 3", "답변 필요"),
            ("탭 4", "로그인 필요"),
            ("탭 5", "확인 필요"),
            ("탭 6", "오류"),
            ("탭 7", "완료"),
        ]
    );
}

#[test]
fn a_status_that_does_not_ask_calls_for_nobody() {
    let mut world = World::of(tabs(2));
    for status in [Status::Idle, Status::Working] {
        world.report(20, that_is(status));
        assert_eq!(world.macos.texts(), NOTHING, "{status:?}");
    }
    for status in [Status::Idle, Status::Working, Status::Blocked] {
        let ended = ended_with(20, that_is(status));
        world.holder.set_the_terminal(ended);
        world.settle();
        assert_eq!(world.macos.texts(), NOTHING, "ended with {status:?}");
    }
}

#[test]
fn the_tab_that_is_looked_at_does_not_call_and_the_one_beside_it_does() {
    let mut world = World::of(tabs(2));
    world.wait(A_MINUTE);
    world.report(10, permission());
    assert_eq!(world.macos.texts(), NOTHING);
    world.report(20, permission());
    assert_eq!(world.macos.texts(), [("탭 2", "허락 필요")]);
}

#[test]
fn the_shown_tab_calls_from_a_window_that_is_not_in_view() {
    let out_of_view: [fn(&mut WindowState); 2] = [
        |window| window.is_visible = false,
        |window| window.is_active = false,
    ];
    for leave in out_of_view {
        let mut world = World::of(tabs(1));
        world.wait(A_MINUTE);
        world.change_the_window(leave);
        world.report(10, that_is(Status::Done));
        assert_eq!(world.macos.texts(), [("탭 1", "완료")]);
    }
}

#[test]
fn a_tab_that_is_looked_at_on_another_device_calls_here() {
    let looked_at_elsewhere = Tab {
        last_report_was_seen: true,
        ..tab(2)
    };
    let mut world = World::of(vec![tab(1), looked_at_elsewhere]);
    world.report(20, permission());
    assert_eq!(world.macos.texts(), [("탭 2", "허락 필요")]);
}

#[test]
fn the_tabs_that_wait_when_the_app_starts_do_not_call() {
    let mut holder = HolderOfATest::with(tabs(3));
    for number in [20, 30] {
        holder.set_the_terminal(Terminal {
            records: vec![permission()],
            ..terminal(number, State::Running)
        });
    }
    let world = World::with(holder, "");
    assert_eq!(world.macos.texts(), NOTHING);
    assert_eq!(world.macos.mark, 0);
}

#[test]
fn the_same_status_calls_no_second_time() {
    let mut world = World::of(tabs(2));
    world.report(20, that_is(Status::Done));
    look_at_the_tab(&mut world, "2");
    let seen = Tab {
        last_report_was_seen: true,
        ..tab(2)
    };
    world.tell_the_tabs(vec![tab(1), seen]);
    world.press_and_let_go(command("1"));
    world.report(
        20,
        StatusRecord {
            count_at_the_last_report: 2,
            ..that_is(Status::Done)
        },
    );
    assert_eq!(world.macos.texts(), NOTHING);
}

#[test]
fn another_kind_of_waiting_calls_again() {
    let mut world = World::of(tabs(2));
    world.report(20, permission());
    look_at_the_tab(&mut world, "2");
    world.press_and_let_go(command("1"));
    assert_eq!(world.macos.texts(), NOTHING);
    world.report(20, question());
    assert_eq!(world.macos.texts(), [("탭 2", "답변 필요")]);
}

#[test]
fn a_call_ends_by_itself_when_its_tab_was_shown_for_a_second() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(2)));
    world.report(20, permission());
    world.press_and_let_go(command("2"));
    world.wait_as_the_app_does(UNTIL_A_TAB_IS_LOOKED_AT - 1);
    assert_eq!(world.macos.texts(), [("탭 2", "허락 필요")]);
    world.wait_as_the_app_does(1);
    assert_eq!(world.macos.texts(), NOTHING);
    assert!(world.labels().contains(&"탭 2, 허락 필요"));
}

#[test]
fn a_second_that_the_person_breaks_off_ends_no_call() {
    let mut world = World::of(tabs(2));
    world.report(20, permission());
    for key in ["2", "1", "2"] {
        world.press_and_let_go(command(key));
        world.wait(UNTIL_A_TAB_IS_LOOKED_AT - 1);
    }
    assert_eq!(world.macos.texts(), [("탭 2", "허락 필요")]);
}

#[test]
fn a_call_ends_when_the_agent_goes_on_or_the_tab_is_closed() {
    let ends: [fn(&mut World); 2] = [
        |world| world.report(20, that_is(Status::Working)),
        |world| world.tell_the_tabs(tabs(1)),
    ];
    for end in ends {
        let mut world = World::of(tabs(2));
        world.report(20, permission());
        end(&mut world);
        assert_eq!(world.macos.texts(), NOTHING);
        assert_eq!(world.macos.mark, 0);
    }
}

#[test]
fn a_notification_has_the_name_the_place_and_the_state_of_its_tab() {
    for place in ["payment", ""] {
        let called = Tab {
            name: "결제".to_owned(),
            place: place.to_owned(),
            ..tab(2)
        };
        let mut world = World::of(vec![tab(1), called]);
        world.report(20, permission());
        let [given] = &world.macos.notifications[..] else {
            panic!("{:?}", world.macos.notifications);
        };
        let expected = Notification {
            number: given.number,
            title: "결제".to_owned(),
            subtitle: place.to_owned(),
            text: "허락 필요".to_owned(),
        };
        assert_eq!(*given, expected);
    }
}

#[test]
fn another_status_that_asks_takes_the_place_of_the_notification() {
    for (before, after, text) in [
        (that_is(Status::Done), that_is(Status::Error), "오류"),
        (permission(), question(), "답변 필요"),
    ] {
        let mut world = World::of(tabs(2));
        world.report(20, before);
        world.report(20, after);
        assert_eq!(world.macos.texts(), [("탭 2", text)]);
        assert_eq!(world.macos.mark, 1);
    }
}

#[test]
fn a_click_on_the_row_takes_the_notification_away() {
    let mut world = World::of(tabs(2));
    world.report(20, permission());
    world.click(1, (row_of_the_list(1), &[]));
    world.wait(UNTIL_A_TAB_IS_LOOKED_AT);
    assert_eq!(world.macos.texts(), NOTHING);
}

#[test]
fn the_mark_counts_the_tabs_that_call() {
    let mut world = World::of(tabs(3));
    for number in [20, 30] {
        world.report(number, permission());
    }
    assert_eq!(world.macos.mark, 2);
    look_at_the_tab(&mut world, "2");
    assert_eq!(world.macos.mark, 1);
    look_at_the_tab(&mut world, "3");
    assert_eq!(world.macos.mark, 0);
}

#[test]
fn a_click_on_a_notification_shows_its_tab_in_a_window_in_front() {
    let out_of_view: [fn(&mut WindowState); 2] = [
        |window| window.is_active = false,
        |window| window.is_visible = false,
    ];
    for leave in out_of_view {
        let mut world = World::of(tabs(3));
        world.change_the_window(leave);
        world.report(30, permission());
        world.forget();
        click_the_notification(&mut world);
        assert!(world.has_told(&Order::Act(Act::ShowTheWindow)));
        world.change_the_window(|window| {
            window.is_active = true;
            window.is_visible = true;
        });
        assert_eq!(world.shown_tab(), Some(3));
        world.type_text("y");
        assert_eq!(world.typed(30), "y");
    }
}

#[test]
fn a_click_on_a_notification_gives_the_keyboard_to_the_agent() {
    let mut world = World::of(vec![with_a_drawer(tab(1)), tab(2)]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.press_and_let_go(command("2"));
    world.report(10, permission());
    click_the_notification(&mut world);
    world.type_text("y");
    assert_eq!(world.holder.typed_into(11), b"");
    assert_eq!(world.typed(10), "y");
    assert_eq!(world.session.app.scene.terminals.len(), 2);
}

#[test]
fn a_click_on_a_notification_closes_what_has_the_keyboard() {
    for opens in ["o", "r", "f"] {
        let mut world = World::with(HolderOfATest::with(tabs(1)), OPENS_A_MENU);
        world.press_and_let_go(command(opens));
        world.change_the_window(|window| window.is_active = false);
        world.report(10, permission());
        world.change_the_window(|window| window.is_active = true);
        click_the_notification(&mut world);
        world.type_text("y");
        assert_eq!(world.typed(10), "y", "{opens}");
    }
}

#[test]
fn a_click_on_the_notification_of_a_closed_tab_shows_the_window_as_it_was() {
    let mut world = World::of(tabs(3));
    world.report(30, permission());
    let number = world.macos.notifications[0].number;
    world.tell_the_tabs(tabs(2));
    world.forget();
    world.tell(Told::TheNotificationWasClicked(number));
    assert!(world.has_told(&Order::Act(Act::ShowTheWindow)));
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn macos_is_asked_for_the_permission_at_the_first_call_and_not_before() {
    let mut world = while_macos(Allowed::NotDecided, Vec::new());
    world.tell_the_tabs(tabs(2));
    world.type_text("a");
    world.report(20, that_is(Status::Working));
    assert_eq!(world.macos.count_of_the_requests, 0);
    world.report(20, permission());
    assert_eq!(world.macos.count_of_the_requests, 1);
}

#[test]
fn a_refused_permission_gives_no_notification_no_notice_and_no_second_question() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(2)));
    world.macos.allows = Allowed::Nothing;
    world.report(20, permission());
    assert_eq!(world.macos.texts(), NOTHING);
    assert_eq!(world.macos.mark, 0);
    assert_eq!(world.macos.count_of_the_requests, 0);
    assert_eq!(world.notice(), None);
    assert!(world.labels().contains(&"탭 2, 허락 필요"));
}

#[test]
fn a_question_without_an_answer_is_asked_again_after_the_next_start() {
    let mut world = while_macos(Allowed::NotDecided, tabs(4));
    for number in [20, 30] {
        world.report(number, permission());
        assert_eq!(world.macos.count_of_the_requests, 1);
    }
    world.start_the_app_again();
    assert_eq!(world.macos.count_of_the_requests, 1);
    world.report(40, permission());
    assert_eq!(world.macos.count_of_the_requests, 2);
}

#[test]
fn the_first_calls_wait_for_the_answer_and_those_that_go_on_are_given() {
    let mut world = while_macos(Allowed::NotDecided, tabs(3));
    for number in [20, 30] {
        world.report(number, permission());
    }
    assert_eq!(world.macos.texts(), NOTHING);
    look_at_the_tab(&mut world, "2");
    the_person_answers(&mut world, Allowed::NotificationsAndMarks);
    assert_eq!(world.macos.texts(), [("탭 3", "허락 필요")]);
    assert_eq!(world.macos.mark, 1);
}

#[test]
fn a_call_leaves_no_mark_where_marks_are_not_allowed() {
    let mut world = while_macos(Allowed::Notifications, tabs(2));
    world.report(20, permission());
    assert_eq!(world.macos.texts(), [("탭 2", "허락 필요")]);
    assert_eq!(world.macos.mark, 0);
}

#[test]
fn what_is_allowed_in_the_system_settings_holds_from_the_next_call_on() {
    let mut world = while_macos(Allowed::Nothing, tabs(4));
    world.report(20, permission());
    world.macos.allows = Allowed::NotificationsAndMarks;
    world.report(30, permission());
    assert_eq!(world.macos.texts(), [("탭 3", "허락 필요")]);
    world.macos.allows = Allowed::Nothing;
    world.report(40, permission());
    assert_eq!(world.macos.texts(), [("탭 3", "허락 필요")]);
    assert_eq!(world.macos.mark, 0);
}

#[test]
fn no_tab_calls_while_the_option_is_off_and_the_row_shows_its_mark() {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(tabs(2)));
    world.write_the_configuration_of_the_user(TURNED_OFF);
    world.macos.allows = Allowed::NotDecided;
    world.begin_the_holder();
    world.start_the_app_again();
    world.report(20, permission());
    assert_eq!(world.macos.count_of_the_requests, 0);
    assert_eq!(world.macos.texts(), NOTHING);
    assert_eq!(world.macos.mark, 0);
    assert!(world.labels().contains(&"탭 2, 허락 필요"));
}

#[test]
fn turning_the_option_off_ends_the_calls() {
    let mut world = that_reads_again(tabs(3));
    for number in [20, 30] {
        world.report(number, permission());
    }
    save(&mut world, TURNED_OFF);
    assert_eq!(world.macos.texts(), NOTHING);
    assert_eq!(world.macos.mark, 0);
}

#[test]
fn turning_the_option_on_again_calls_for_the_next_tab_alone() {
    let mut world = that_reads_again(tabs(3));
    save(&mut world, TURNED_OFF);
    world.report(20, permission());
    save(&mut world, TURNED_ON);
    assert_eq!(world.macos.texts(), NOTHING);
    world.report(30, permission());
    assert_eq!(world.macos.texts(), [("탭 3", "허락 필요")]);
}
