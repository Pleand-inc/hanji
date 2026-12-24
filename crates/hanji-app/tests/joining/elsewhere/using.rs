#![cfg(test)]

use hanji_protocol::answer::Refusal;
use hanji_protocol::tabs::Tab;
use hanji_protocol::viewer::FromViewer;

use super::far_computer::tabs_named_after;
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::{ENTER, command, letter, named};
use crate::world::with_a_drawer;

const OF_THE_COMMAND: &str = "main.rs";
const TOO_MANY_TABS: &str = "탭은 64개까지 열 수 있어요. 탭을 닫고 다시 시도해 주세요";

fn changes_asked_of(heard: &[FromViewer]) -> usize {
    heard
        .iter()
        .filter(|message| matches!(message, FromViewer::ChangeTabs(_) | FromViewer::Start(_)))
        .count()
}

fn asks_the_other_computer_by(others: &mut WorldWithOthers, key: &str) {
    let before = changes_asked_of(&others.computer(AT_WORK).holder.heard);
    others.world.press_and_let_go(command(key));
    others.wait_until("a request at the other computer", |others| {
        changes_asked_of(&others.computer(AT_WORK).holder.heard) > before
    });
}

fn tabs_with_a_drawer_in_the_last(count: u64) -> Vec<Tab> {
    let mut tabs = tabs_named_after(AT_WORK, count);
    let last = tabs.pop().unwrap();
    tabs.push(with_a_drawer(last));
    tabs
}

fn opens_the_drawer_of_the_last_tab(others: &mut WorldWithOthers, count: u64) {
    asks_the_other_computer_by(others, "j");
    let holder = &mut others.computer_mut(AT_WORK).holder;
    holder.take_the_tabs(tabs_with_a_drawer_in_the_last(count));
    holder.accept_the_last();
    others.wait_until("the drawer", |others| {
        others.world.session.app.scene.terminals.len() == 2
    });
    others.steps(20);
}

#[test]
fn a_tab_and_its_drawer_are_opened_and_used_at_the_other_computer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.world.forget();
    asks_the_other_computer_by(&mut others, "t");
    let holder = &mut others.computer_mut(AT_WORK).holder;
    holder.take_the_tabs(tabs_named_after(AT_WORK, 4));
    holder.accept_the_last_with(4);
    others.wait_until("the new tab", |others| others.world.shown_tab() == Some(4));
    opens_the_drawer_of_the_last_tab(&mut others, 4);
    others.world.press_and_let_go(letter("e"));
    others.world.press_and_let_go(named(ENTER));
    others.wait_until("the command at the other computer", |others| {
        others.computer(AT_WORK).holder.typed_into(41) == b"e\r"
    });
    others.puts_a_screen(AT_WORK, (41, &[OF_THE_COMMAND]));
    others.wait_until("the output of the command", |others| {
        others
            .world
            .rows_shown(1)
            .iter()
            .any(|row| row == OF_THE_COMMAND)
    });
    assert!(others.world.labels().contains(&"회사 맥 4"));
    assert_eq!(changes_asked_of(&others.world.holder.heard), 0);
    for terminal in [10, 11, 20, 40, 41] {
        assert_eq!(others.world.holder.typed_into(terminal), b"");
    }
}

#[test]
fn a_refusal_of_the_other_computer_is_told_as_one_of_this_computer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    asks_the_other_computer_by(&mut others, "t");
    let holder = &mut others.computer_mut(AT_WORK).holder;
    holder.refuse_the_last(Refusal::TooManyTabs);
    others.wait_for_the_notice(TOO_MANY_TABS);
    assert_eq!(others.world.shown_tab(), Some(1));
}

#[test]
fn the_tab_and_the_drawer_of_before_have_the_keys_after_a_cut() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.puts_a_screen(AT_WORK, (30, &["셋째"]));
    others.world.press_and_let_go(command("3"));
    others.wait_until("the third tab", |others| {
        others.world.shown_tab() == Some(3)
    });
    opens_the_drawer_of_the_last_tab(&mut others, 3);
    others.puts_a_screen(AT_WORK, (31, &["서랍"]));
    others.cut_every_connection();
    others.wait_until("another channel", |others| {
        let terminals = &others.world.session.app.scene.terminals;
        others.computer(AT_WORK).holder.count_of_the_attached == 2
            && terminals.iter().all(|terminal| !terminal.is_lost)
    });
    assert_eq!(others.world.shown_tab(), Some(3));
    others.world.type_text("a");
    others.wait_until("a key in the drawer", |others| {
        others.computer(AT_WORK).holder.typed_into(31) == b"a"
    });
    assert_eq!(others.computer(AT_WORK).holder.typed_into(30), b"");
}
