#![cfg(test)]

use hanji_configuration::pipe::told::Told;
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::FromViewer;

use crate::drawn::has_a_text_in_a_box_at_the_end_of_the_terminal;
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, command, named};
use crate::settings::shown::{choose_in, opened_with};
use crate::world::{World, tab, tabs, with_a_drawer};

const NO_TAB: &str = "열린 탭이 없어요";
const AGENT_ENDED: &str = "에이전트가 끝났어요. Enter를 누르면 다시 시작해요";
const NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB: u32 = 10;

fn openings(world: &World) -> Vec<(&str, bool)> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message
                && let TabChange::Open(opening) = &asked.change
            {
                let program = opening.start.program.as_str();
                Some((program, opening.only_when_there_is_none))
            } else {
                None
            }
        })
        .collect()
}

pub fn started(world: &World) -> Vec<TerminalNumber> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Start(start) = message {
                Some(start.terminal)
            } else {
                None
            }
        })
        .collect()
}

pub fn that_are_off(count: u64) -> HolderOfATest {
    let mut holder = HolderOfATest::with(tabs(count));
    for number in 1..=count {
        holder.set_the_state_of(number * 10, State::NotStarted);
    }
    holder
}

#[test]
fn the_app_opens_a_tab_when_it_starts_and_there_is_none() {
    let mut world = World::of(Vec::new());
    assert_eq!(openings(&world), [("claude", true)]);
    world.tell_the_tabs(tabs(1));
    world.holder.accept_the_last_with(1);
    world.settle();
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(openings(&World::of(tabs(1))), []);
}

#[test]
fn a_window_whose_last_tab_closed_offers_a_new_one() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.tell_the_tabs(Vec::new());
    assert_eq!(openings(&world), []);
    for label in [NO_TAB, "새 탭"] {
        assert!(world.labels().contains(&label), "{label}");
    }
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB));
    assert_eq!(openings(&world), [("claude", false)]);
}

#[test]
fn an_opening_that_was_refused_is_told_and_shows_no_tab() {
    let mut world = World::of(tabs(1));
    world.tell_the_tabs(Vec::new());
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB));
    world.holder.refuse_the_last(Refusal::CommandMissing {
        program: "claude".to_owned(),
    });
    world.settle();
    let text = "명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요";
    assert!(world.labels().contains(&text));
    assert_eq!(world.notice(), None);
    assert_eq!(world.shown_tab(), None);
}

#[test]
fn a_text_names_the_folder_or_the_program_as_it_is() {
    let of_the_folder = Refusal::FolderMissing {
        folder: "~/Work Files".to_owned(),
    };
    let of_the_program = Refusal::CommandMissing {
        program: "my-agent".to_owned(),
    };
    for (refusal, name) in [
        (of_the_folder, "~/Work Files"),
        (of_the_program, "my-agent"),
    ] {
        let mut world = World::of(tabs(1));
        world.press_and_let_go(command("t"));
        world.holder.refuse_the_last(refusal);
        world.settle();
        let notice = world.notice().unwrap();
        assert!(notice.contains(name), "{notice}");
    }
}

#[test]
fn every_agent_starts_again_in_a_new_holder_when_the_options_ask_for_all_at_once() {
    let at_once = "(set-options! :start-agents :at-once)";
    let mut world = World::with(HolderOfATest::with(tabs(3)), at_once);
    assert_eq!(started(&world), []);
    world.end_the_holder();
    world.holder.number = 2;
    for agent in [10, 20, 30] {
        world.holder.set_the_state_of(agent, State::NotStarted);
    }
    world.begin_the_holder();
    for _ in 0..20 {
        world.wait(100);
    }
    assert_eq!(started(&world), [10, 20, 30].map(TerminalNumber));
}

#[test]
fn a_new_tab_is_shown_with_its_agent_focused() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.forget();
    world.press_and_let_go(command("t"));
    world.tell_the_tabs(vec![with_a_drawer(tab(1)), tab(2)]);
    assert_eq!(world.shown_tab(), Some(1));
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
    world.type_text("a");
    assert_eq!(world.typed(20), "a");
}

#[test]
fn the_neighbour_of_a_closed_tab_is_shown() {
    let mut world = World::of(tabs(3));
    world.press_and_let_go(command("2"));
    world.tell_the_tabs(vec![tab(1), tab(3)]);
    assert_eq!(world.shown_tab(), Some(3));
    world.tell_the_tabs(vec![tab(1)]);
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn an_app_that_starts_again_shows_the_tab_of_before() {
    let mut world = World::of(tabs(3));
    world.press_and_let_go(command("3"));
    world.start_the_app_again();
    assert_eq!(world.shown_tab(), Some(3));
    world.holder.tabs = tabs(2);
    world.start_the_app_again();
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn an_agent_that_is_off_starts_when_its_tab_is_shown() {
    let mut world = World::with(that_are_off(3), "");
    assert_eq!(started(&world), [TerminalNumber(10)]);
    world.forget();
    world.press_and_let_go(command("3"));
    assert_eq!(started(&world), [TerminalNumber(30)]);
}

#[test]
fn an_agent_that_is_off_waits_for_the_next_start_of_the_app_after_all_were_chosen() {
    let mut world = opened_with(tabs(2), &[]);
    world.holder.set_the_state_of(20, State::NotStarted);
    world.settle();
    world.forget();
    choose_in(&mut world, "꺼진 탭 시작", "바로");
    assert_eq!(started(&world), []);
    world.start_the_app_again();
    assert_eq!(started(&world), [TerminalNumber(20)]);
}

#[test]
fn an_agent_that_is_off_waits_until_the_window_can_be_seen() {
    let mut world = World::unattached(that_are_off(1), "");
    world.begin_the_holder();
    world.change_the_window(|window| window.is_visible = false);
    assert_eq!(started(&world), []);
    world.change_the_window(|window| window.is_visible = true);
    assert_eq!(started(&world), [TerminalNumber(10)]);
}

#[test]
fn enter_starts_the_agent_of_an_ended_tab_and_another_key_does_not() {
    let mut world = World::of(tabs(1));
    world.show(10, &["last row"]);
    let ended = State::Ended(End::Status(1));
    world.holder.set_the_state_of(10, ended);
    world.settle();
    world.forget();
    assert!(world.labels().contains(&AGENT_ENDED));
    assert_eq!(world.rows_shown(0)[0], "last row");
    world.type_text("a");
    assert_eq!(started(&world), []);
    world.press_and_let_go(named(ENTER));
    assert_eq!(started(&world), [TerminalNumber(10)]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_tab_whose_agent_ended_stays_with_its_name_its_drawer_and_its_last_screen() {
    let second = Tab {
        name: "로그인".to_owned(),
        ..with_a_drawer(tab(2))
    };
    let mut world = World::of(vec![tab(1), second, tab(3)]);
    world.change_the_window(|window| window.size.width = 1_200.0);
    world.press_and_let_go(command("2"));
    world.show(20, &["left by the agent"]);
    let width = world.area_of_the_terminal(0).width;
    assert!((width - 1_000.0).abs() < f32::EPSILON, "{width}");
    let names = |world: &World| -> Vec<String> {
        let names = world.labels().into_iter();
        names
            .filter(|label| ["탭 1", "로그인", "탭 3"].contains(label))
            .map(str::to_owned)
            .collect()
    };
    let names_before = names(&world);
    assert_eq!(names_before, ["탭 1", "로그인", "탭 3"]);
    world
        .holder
        .set_the_state_of(20, State::Ended(End::Status(0)));
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(names(&world), names_before);
    assert_eq!(world.rows_shown(0)[0], "left by the agent");
    assert!(world.labels().contains(&AGENT_ENDED));
    assert!(has_a_text_in_a_box_at_the_end_of_the_terminal(&world, 0));
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.type_text("a");
    assert_eq!(world.typed(21), "a");
}

#[test]
fn an_agent_that_ends_leaves_the_keyboard_in_the_drawer_that_had_it() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world
        .holder
        .set_the_state_of(10, State::Ended(End::Status(0)));
    world.settle();
    world.forget();
    world.type_text("l");
    assert!(world.labels().contains(&AGENT_ENDED));
    assert_eq!(world.session.app.scene.terminals.len(), 2);
    assert_eq!(world.typed(11), "l");
}

#[test]
fn an_agent_that_ends_while_it_has_the_keyboard_sends_no_key_to_the_drawer() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
    world
        .holder
        .set_the_state_of(10, State::Ended(End::Status(0)));
    world.settle();
    world.forget();
    world.type_text("l");
    assert_eq!(world.typed(11), "");
}

#[test]
fn a_start_that_failed_says_why_in_the_place_of_the_terminal() {
    let mut world = World::with(that_are_off(1), "");
    world.holder.refuse_the_last(Refusal::FolderMissing {
        folder: "~/gone".to_owned(),
    });
    world.settle();
    let why = "폴더를 열 수 없어요: ~/gone. 폴더를 되돌린 뒤 Enter를 눌러 주세요";
    assert!(world.labels().contains(&why));
    assert_eq!(world.notice(), None);
    world.forget();
    world.press_and_let_go(named(ENTER));
    assert_eq!(started(&world), [TerminalNumber(10)]);
    assert!(!world.labels().contains(&why));
}

#[test]
fn the_keys_follow_the_drawer_and_come_back_to_the_terminal_that_had_them() {
    let mut world = World::of(vec![tab(1), tab(2)]);
    world.forget();
    world.press_and_let_go(command("j"));
    world.tell_the_tabs(vec![with_a_drawer(tab(1)), tab(2)]);
    world.holder.accept_the_last();
    world.settle();
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
    world.press_and_let_go(command("2"));
    world.press_and_let_go(command("1"));
    world.type_text("b");
    assert_eq!(world.typed(11), "b");
    world.tell_the_tabs(tabs(2));
    world.type_text("c");
    assert_eq!(world.typed(10), "c");
}

#[test]
fn a_command_that_closes_a_tab_with_work_asks_first() {
    for (button, confirmed) in [(7, 1), (8, 0)] {
        let mut world = World::of(tabs(1));
        world.forget();
        world.press_and_let_go(command("w"));
        let needs_an_answer = Refusal::NeedsConfirmation(WouldStop::TheAgent);
        world.holder.refuse_the_last(needs_an_answer);
        world.settle();
        let question = "탭을 닫을까요? 에이전트의 작업이 중단되고, 되돌릴 수 없어요";
        assert!(world.labels().contains(&question));
        world.forget();
        world.press_an_element(button);
        let is_confirmed = |message: &&FromViewer| {
            matches!(message, FromViewer::ChangeTabs(asked)
                if matches!(asked.change, TabChange::Close { is_confirmed: true, .. }))
        };
        let count = world.holder.heard.iter().filter(is_confirmed).count();
        assert_eq!(count, confirmed);
        assert!(!world.labels().contains(&question));
    }
}
