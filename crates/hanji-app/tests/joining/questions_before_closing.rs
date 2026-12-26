#![cfg(test)]

use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::{Status, StatusRecord};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, ESCAPE, command, letter, named, with};
use crate::world::{LONGEST_WAIT_FOR_THE_ELEMENTS, World, cell, tab, tabs, with_a_drawer};

const BUTTON_THAT_CLOSES: u32 = 7;
const BUTTON_THAT_CANCELS: u32 = 8;
const ABOUT_THE_AGENT: &str = "탭을 닫을까요? 에이전트의 작업이 중단되고, 되돌릴 수 없어요";
const CLOSES_BOTH: &str = r#"
(define-command 'close-both (lambda () (begin (close-tab 1) (close-tab 2))))
(bind-key "cmd+e" 'close-both)
"#;

type Way = fn(&mut World);

fn by_the_button_that_closes(world: &mut World) {
    world.press_an_element(BUTTON_THAT_CLOSES);
}

fn by_command_with_return(world: &mut World) {
    world.press_and_let_go(with(named(ENTER), &[Modifier::Command]));
}

fn by_the_button_that_cancels(world: &mut World) {
    world.press_an_element(BUTTON_THAT_CANCELS);
}

fn by_escape(world: &mut World) {
    world.press_and_let_go(named(ESCAPE));
}

fn whose_agents_are(status: Status, tabs: Vec<Tab>) -> World {
    let agents: Vec<u64> = tabs.iter().map(|tab| tab.agent.0).collect();
    let mut world = World::with(HolderOfATest::with(tabs), CLOSES_BOTH);
    for agent in agents {
        let record = StatusRecord {
            status,
            ..World::record()
        };
        world.report(agent, record);
    }
    world.forget();
    world
}

fn needs_a_confirmation(world: &mut World, stops: WouldStop) {
    world
        .holder
        .refuse_the_last(Refusal::NeedsConfirmation(stops));
    world.settle();
}

fn asks_whether_to_close_the_shown_tab(world: &mut World, stops: WouldStop) {
    world.press_and_let_go(command("w"));
    needs_a_confirmation(world, stops);
    world.forget();
}

fn closings(world: &World) -> Vec<(u64, bool)> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message
                && let TabChange::Close { tab, is_confirmed } = asked.change
            {
                Some((tab.0, is_confirmed))
            } else {
                None
            }
        })
        .collect()
}

fn asks_for_a_change(world: &World) -> bool {
    let mut heard = world.holder.heard.iter();
    heard.any(|message| matches!(message, FromViewer::ChangeTabs(_)))
}

fn questions_shown(world: &World) -> usize {
    let labels = world.labels();
    labels
        .iter()
        .filter(|label| **label == ABOUT_THE_AGENT)
        .count()
}

#[test]
fn a_tab_that_was_not_closed_leaves_the_keyboard_in_the_terminal_of_before() {
    let ways: [Way; 2] = [by_the_button_that_cancels, by_escape];
    for cancel in ways {
        for (is_in_the_drawer, holds, other) in [(false, 10, 11), (true, 11, 10)] {
            let mut world = whose_agents_are(Status::Working, vec![with_a_drawer(tab(1))]);
            let clicked = if is_in_the_drawer {
                world.in_the_drawer(1, 1)
            } else {
                cell(1, 0)
            };
            world.click(1, (clicked, &[]));
            asks_whether_to_close_the_shown_tab(&mut world, WouldStop::TheAgent);
            assert_eq!(questions_shown(&world), 1);
            cancel(&mut world);
            assert_eq!(questions_shown(&world), 0);
            assert!(!asks_for_a_change(&world));
            assert_eq!(world.shown_tab(), Some(1));
            world.type_text("a");
            assert_eq!(world.holder.typed_into(holds), b"a");
            assert_eq!(world.holder.typed_into(other), b"");
        }
    }
}

#[test]
fn a_question_goes_when_another_viewer_closes_its_tab() {
    let mut world = whose_agents_are(Status::Working, tabs(2));
    asks_whether_to_close_the_shown_tab(&mut world, WouldStop::TheAgent);
    assert_eq!(questions_shown(&world), 1);
    world.tell_the_tabs(vec![tab(2)]);
    assert_eq!(questions_shown(&world), 0);
    by_the_button_that_closes(&mut world);
    by_command_with_return(&mut world);
    assert!(!asks_for_a_change(&world));
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn a_command_that_closes_two_tabs_asks_about_one_after_the_other() {
    let mut world = whose_agents_are(Status::Working, tabs(2));
    world.press_and_let_go(command("e"));
    for _ in 0..2 {
        needs_a_confirmation(&mut world, WouldStop::TheAgent);
        assert_eq!(questions_shown(&world), 1);
    }
    assert_eq!(closings(&world), [(1, false), (2, false)]);
    world.forget();
    by_the_button_that_cancels(&mut world);
    assert_eq!(questions_shown(&world), 1);
    assert!(!asks_for_a_change(&world));
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    by_the_button_that_closes(&mut world);
    assert_eq!(questions_shown(&world), 0);
    assert_eq!(closings(&world), [(2, true)]);
}

#[test]
fn command_with_return_closes_the_tab_as_the_button_does() {
    let ways: [Way; 2] = [by_the_button_that_closes, by_command_with_return];
    for confirm in ways {
        let mut world = whose_agents_are(Status::Working, tabs(1));
        asks_whether_to_close_the_shown_tab(&mut world, WouldStop::TheAgent);
        confirm(&mut world);
        assert_eq!(closings(&world), [(1, true)]);
        assert_eq!(questions_shown(&world), 0);
        assert_eq!(world.holder.typed_into(10), b"");
    }
}

#[test]
fn another_key_neither_answers_the_question_nor_reaches_a_terminal() {
    let mut world = whose_agents_are(Status::Blocked, tabs(1));
    asks_whether_to_close_the_shown_tab(&mut world, WouldStop::TheAgent);
    for key in [letter("y"), named(ENTER), command("t")] {
        world.press_and_let_go(key);
        assert_eq!(questions_shown(&world), 1);
    }
    assert_eq!(world.holder.typed_into(10), b"");
    assert!(!asks_for_a_change(&world));
}

#[test]
fn a_question_names_what_stops_in_the_drawer() {
    let cases = [
        (
            WouldStop::TheCommandInTheDrawer,
            Status::Idle,
            "탭을 닫을까요? 서랍에서 실행 중인 명령이 중단되고, 되돌릴 수 없어요",
        ),
        (
            WouldStop::Both,
            Status::Working,
            "탭을 닫을까요? 에이전트의 작업과 서랍에서 실행 중인 명령이 중단되고, 되돌릴 수 없어요",
        ),
    ];
    for (stops, status, question) in cases {
        let mut world = whose_agents_are(status, vec![with_a_drawer(tab(1))]);
        asks_whether_to_close_the_shown_tab(&mut world, stops);
        assert!(world.labels().contains(&question), "{question}");
    }
}
