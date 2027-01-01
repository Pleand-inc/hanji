#![cfg(test)]

use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::Status;

use crate::attention::{permission, that_is};
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tabs, with_a_drawer};

pub const PAUSE_OF_THE_PERSON: u64 = 2_000;
pub const STAND_OF_A_LINE: u64 = 60_000;
pub const AN_HOUR: u64 = 3_600_000;
pub const GOES_TO_WHAT_IS_BLOCKED: &str = "(add-hook :tab-blocked (lambda (id) (select-tab id)))";
pub const GOES_TO_WHAT_IS_DONE: &str = "(add-hook :tab-done (lambda (id) (select-tab id)))";
pub const NOTES: &str = r#"
(define (note word)
  (lambda (id) (log-message (string-append "ran " word " " (number->string id)))))"#;
pub const NOTES_WHAT_IS_DONE: &str = r#"(add-hook :tab-done (note "done"))"#;
const WORD_BEFORE_A_NOTE: &str = "ran ";

pub fn that_adds(functions: &str, tabs: Vec<Tab>) -> World {
    let more = format!("{NOTES}\n{functions}");
    let mut world = World::with(HolderOfATest::with(tabs), &more);
    world.forget();
    world
}

pub fn that_notes_what_is_done(count_of_the_tabs: u64) -> World {
    that_adds(NOTES_WHAT_IS_DONE, tabs(count_of_the_tabs))
}

pub fn noted(world: &World) -> Vec<String> {
    let log = world.log_of_the_configuration();
    log.lines()
        .filter_map(|line| Some(line.split_once(WORD_BEFORE_A_NOTE)?.1.to_owned()))
        .collect()
}

pub fn is_blocked(world: &mut World, tab: u64) {
    world.report(tab * 10, permission());
}

pub fn is_done(world: &mut World, tab: u64) {
    world.report(tab * 10, that_is(Status::Done));
}

pub fn works(world: &mut World, tab: u64) {
    world.report(tab * 10, that_is(Status::Working));
}

pub fn seen(tab: Tab) -> Tab {
    Tab {
        last_report_was_seen: true,
        ..tab
    }
}

pub fn send_the_line(world: &mut World) {
    world.press_and_let_go(named(ENTER));
}

pub fn open_the_drawer_that_was_asked_for(world: &mut World, others: Vec<Tab>) {
    assert_ne!(changes(world), NO_CHANGE);
    let mut tabs = others;
    for held in &mut tabs {
        if held.number.0 == 1 {
            *held = with_a_drawer(held.clone());
        }
    }
    world.holder.take_the_tabs(tabs);
    world.holder.accept_the_last();
    world.settle();
}
