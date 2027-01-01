#![cfg(test)]

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::Told;
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::tabs::TabChange;

use super::added::{is_blocked, is_done, that_adds};
use crate::menus_of_commands::{last_menu, last_panel};
use crate::names::field;
use crate::pressed_keys::command;
use crate::settings::shown::{are_open, started_with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs, with_a_drawer};

const ANSWERS: &str = "
(define (answer id) (send-text id :agent \"1\\n\"))
(define-command 'answer-the-shown (lambda () (answer (get (view) :selected))))
(bind-key \"cmd+e\" 'answer-the-shown)
(add-hook :tab-blocked (lambda (id) (answer id)))";

fn notice_about(moment: &str, function: &str) -> String {
    format!("{moment} 함수: 사람이 누른 명령에서만 할 수 있어요: {function}")
}

#[test]
fn an_agent_gets_no_answer_that_no_person_gave_and_gets_the_same_by_a_key() {
    let mut world = that_adds(ANSWERS, tabs(2));
    is_blocked(&mut world, 2);
    assert_eq!(world.holder.typed_into(20), b"");
    let notice = notice_about(":tab-blocked", "send-text");
    assert_eq!(world.notice(), Some(notice.as_str()));

    world.press_and_let_go(command("2"));
    world.press_and_let_go(command("e"));
    assert_eq!(world.typed(20), "1\r");
}

#[test]
fn an_agent_gets_nothing_from_the_clipboard() {
    let pastes = "(add-hook :tab-blocked
  (lambda (id) (begin (select-tab id) (focus :agent) (paste))))";
    let mut world = that_adds(pastes, tabs(2));
    is_blocked(&mut world, 2);
    assert!(
        !world
            .orders
            .iter()
            .any(|order| matches!(order, Order::ReadTheClipboard { .. }))
    );
    assert_eq!(world.typed(20), "");
    let notice = notice_about(":tab-blocked", "paste");
    assert_eq!(world.notice(), Some(notice.as_str()));
}

#[test]
fn the_quick_terminal_is_neither_shown_nor_hidden() {
    let toggles = "(add-hook :tab-done (lambda (id) (toggle-quick-terminal)))";
    let mut world = that_adds(toggles, tabs(1));
    is_done(&mut world, 1);
    assert!(!world.has_told(&Order::Act(Act::ShowOrHideTheQuickTerminal)));
    let notice = notice_about(":tab-done", "toggle-quick-terminal");
    assert_eq!(world.notice(), Some(notice.as_str()));
}

#[test]
fn nothing_opens_in_which_a_person_types_or_chooses() {
    let calls = [
        ("open-find", "(open-find)"),
        ("open-command-palette", "(open-command-palette)"),
        ("open-settings", "(open-settings)"),
        ("edit-name", "(edit-name id)"),
        ("show-menu", "(show-menu (list \"메뉴\"))"),
        ("choose-folder", "(choose-folder \"폴더\" 'open)"),
        ("choose-font", "(choose-font 'use)"),
        ("edit-configuration", "(edit-configuration)"),
    ];
    for (name, call) in calls {
        let init = format!("(add-hook :tab-done (lambda (id) {call}))");
        let mut world = started_with(tabs(2), &[("init.scm", &init)]);
        is_done(&mut world, 2);
        let notice = notice_about(":tab-done", name);
        assert_eq!(world.notice(), Some(notice.as_str()));
        assert!(field(&world).is_none());
        assert!(!are_open(&world));
        assert!(last_menu(&world).is_none());
        assert!(last_panel(&world).is_none());
        world.type_text("l");
        assert_eq!(world.typed(10), "l");
    }
}

#[test]
fn a_tab_whose_programs_run_stays_and_no_question_opens() {
    let closes = "(add-hook :tab-blocked (lambda (id) (close-tab id)))";
    let mut world = that_adds(closes, tabs(2));
    is_blocked(&mut world, 2);
    world
        .holder
        .refuse_the_last(Refusal::NeedsConfirmation(WouldStop::TheAgent));
    world.settle();
    assert!(!world.labels().contains(&"취소"));
    assert_eq!(
        world.notice(),
        Some(":tab-blocked 함수: 실행 중인 작업이 있어서 탭을 닫지 않았어요")
    );
    world.type_text("l");
    assert_eq!(world.typed(10), "l");
}

#[test]
fn a_tab_whose_agent_has_ended_is_closed() {
    let closes = "(add-hook :tab-done (lambda (id) (close-tab id)))";
    let mut world = that_adds(closes, tabs(2));
    is_done(&mut world, 2);
    assert!(matches!(
        changes(&world)[..],
        [TabChange::Close { tab, is_confirmed: false }] if tab.0 == 2
    ));
    world.tell_the_tabs(tabs(1));
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(world.notice(), None);
}

#[test]
fn the_shell_of_the_drawer_runs_a_line() {
    let sends = "(add-hook :tab-done (lambda (id) (send-text id :drawer \"git status\\n\")))";
    let mut world = that_adds(sends, vec![with_a_drawer(tab(1))]);
    is_done(&mut world, 1);
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(world.typed(11), "git status\r");
}

fn is_minimised(world: &mut World) {
    world.change_the_window(|window| {
        window.is_active = false;
        window.is_visible = false;
    });
}

fn is_closed(world: &mut World) {
    is_minimised(world);
    world.tell(Told::TheWindowWasClosed);
}

#[test]
fn a_window_that_is_behind_or_gone_stays_there_and_shows_the_tab_when_the_person_comes() {
    let goes: [fn(&mut World); 3] = [
        |world| world.change_the_window(|window| window.is_active = false),
        is_minimised,
        is_closed,
    ];
    for go in goes {
        let goes_there = "(add-hook :tab-blocked (lambda (id) (select-tab id)))";
        let mut world = that_adds(goes_there, tabs(2));
        go(&mut world);
        is_blocked(&mut world, 2);
        world.wait(60_000);
        assert!(!world.has_told(&Order::Act(Act::ShowTheWindow)));
        world.change_the_window(|window| {
            window.is_active = true;
            window.is_visible = true;
        });
        assert_eq!(world.shown_tab(), Some(2));
    }
}
