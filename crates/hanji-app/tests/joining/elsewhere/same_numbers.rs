#![cfg(test)]

use std::fs;

use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::viewer::FromViewer;

use super::far_computer::tabs_named_after;
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::command;
use crate::world::tabs;

const NAME_THE_THIRD: &str = "(define-command 'review (lambda () (name-tab 3 \"review\")))
     (bind-key \"cmd+g\" 'review)
     (set-options! :relay \"relay.example.org\")";

pub fn changes_in(heard: &[FromViewer]) -> Vec<&TabChange> {
    heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message {
                Some(&asked.change)
            } else {
                None
            }
        })
        .collect()
}

fn tab_that_is_kept(others: &WorldWithOthers) -> String {
    let file = others.world.folder.join("h/shown-tab");
    fs::read_to_string(file).unwrap().trim().to_owned()
}

#[test]
fn a_tab_with_the_number_of_a_tab_of_this_computer_is_named_at_the_shown_computer_alone() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others
        .world
        .write_the_configuration_of_the_user(NAME_THE_THIRD);
    others.start_the_app_again();
    others.world.tell_the_tabs(tabs(3));
    others.attach_to(AT_WORK);
    others.world.forget();

    others.world.press_and_let_go(command("g"));
    others.wait_until("a request at the other computer", |others| {
        !changes_in(&others.computer(AT_WORK).holder.heard).is_empty()
    });
    let names_the_third = TabChange::Name {
        tab: TabNumber(3),
        name: "review".to_owned(),
    };
    let holder = &mut others.computer_mut(AT_WORK).holder;
    assert_eq!(changes_in(&holder.heard), [&names_the_third]);
    let mut named = tabs_named_after(AT_WORK, 2);
    named.push(Tab {
        name: "review".to_owned(),
        ..tabs(3).remove(2)
    });
    holder.take_the_tabs(named);
    holder.accept_the_last();

    others.wait_until("the name", |others| {
        others.world.labels().contains(&"review")
    });
    let none: [&TabChange; 0] = [];
    assert_eq!(changes_in(&others.world.holder.heard), none);
    others.choose_this_computer();
    others.wait_until("the tabs of this computer", |others| {
        others.world.labels().contains(&"탭 3")
    });
    assert!(!others.world.labels().contains(&"review"));
}

#[test]
fn the_tab_that_is_kept_is_the_last_one_shown_of_this_computer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);

    others.world.press_and_let_go(command("2"));
    assert_eq!(others.world.shown_tab(), Some(2));
    assert_eq!(tab_that_is_kept(&others), "2");

    others.attach_to(AT_WORK);
    others.world.press_and_let_go(command("3"));
    others.wait_until("the third tab of the other computer", |others| {
        others.world.shown_tab() == Some(3)
    });
    assert_eq!(tab_that_is_kept(&others), "2");
}
