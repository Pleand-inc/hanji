#![cfg(test)]

use std::path::Path;

use hanji_holder::tabs::{Act, Reaction, Saving, Sent};
use hanji_protocol::answer::{Outcome, Refusal, WouldStop};
use hanji_protocol::numbers::{RequestNumber, TabNumber};
use hanji_protocol::tabs::{ChangeTabs, Tab, TabChange};
use hanji_protocol::terminal::Status;

use crate::holder::{
    FAILED, HOME, Holder, OTHER_VIEWER, ROOM, VIEWER, outcome_in, outcomes_in, record, refused,
};

fn close(tab: TabNumber) -> TabChange {
    TabChange::Close {
        tab,
        is_confirmed: false,
    }
}

fn close_that_a_person_confirmed(tab: TabNumber) -> TabChange {
    TabChange::Close {
        tab,
        is_confirmed: true,
    }
}

fn closes_while_the_drawer_runs_a_command(holder: &mut Holder, tab: &Tab) -> Reaction {
    let message = ChangeTabs {
        request: RequestNumber(99),
        change: close(tab.number),
    };
    let drawer = tab.drawer;
    let sent = Sent {
        by: VIEWER,
        message,
    };
    holder
        .tabs
        .change((sent, Path::new(HOME)), |terminal| Some(terminal) == drawer)
}

fn agent_has_the_status(holder: &mut Holder, tab: &Tab, status: Status) {
    holder.reports(tab.agent, &[record(None, status, 1)]);
}

#[test]
fn a_closed_tab_is_gone_and_both_its_programs_are_ended() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    let reaction = holder.asks(close_that_a_person_confirmed(tab.number));
    assert_eq!(
        reaction.acts,
        [Act::Close(tab.agent), Act::Close(tab.drawer.unwrap())]
    );
    assert!(reaction.list_changed);
    assert_eq!(reaction.saving, Some(Saving::BeforeTheAnswers));
    assert_eq!(outcome_in(&reaction), Outcome::Accepted);
    assert_eq!(holder.tabs.list(), []);
    assert_eq!(holder.tabs.state_of(tab.agent), None);
}

#[test]
fn an_agent_that_works_or_waits_or_never_reported_is_asked_about() {
    for status in [Some(Status::Working), Some(Status::Blocked), None] {
        let (mut holder, tab) = Holder::with_a_tab();
        if let Some(status) = status {
            agent_has_the_status(&mut holder, &tab, status);
        }
        let before = holder.tabs.list();
        let reaction = holder.asks(close(tab.number));
        assert_eq!(
            outcome_in(&reaction),
            refused(Refusal::NeedsConfirmation(WouldStop::TheAgent)),
            "{status:?}"
        );
        assert_eq!(reaction.acts, []);
        assert_eq!(holder.tabs.list(), before);
    }
}

#[test]
fn an_agent_that_rests_is_closed_without_a_question() {
    for status in [Status::Idle, Status::Done, Status::Error] {
        let (mut holder, tab) = Holder::with_an_open_drawer();
        agent_has_the_status(&mut holder, &tab, status);
        let reaction = holder.asks(close(tab.number));
        assert_eq!(outcome_in(&reaction), Outcome::Accepted, "{status:?}");
    }
}

#[test]
fn a_command_in_the_drawer_is_asked_about() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    agent_has_the_status(&mut holder, &tab, Status::Idle);
    let reaction = closes_while_the_drawer_runs_a_command(&mut holder, &tab);
    assert_eq!(
        outcome_in(&reaction),
        refused(Refusal::NeedsConfirmation(WouldStop::TheCommandInTheDrawer))
    );
}

#[test]
fn an_agent_and_a_command_are_asked_about_together() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    agent_has_the_status(&mut holder, &tab, Status::Working);
    let reaction = closes_while_the_drawer_runs_a_command(&mut holder, &tab);
    assert_eq!(
        outcome_in(&reaction),
        refused(Refusal::NeedsConfirmation(WouldStop::Both))
    );
}

#[test]
fn a_tab_whose_agent_does_not_run_is_closed_without_a_question() {
    let (mut ended, tab) = Holder::with_a_tab();
    ended.ends(tab.agent, FAILED);
    let (before, _) = Holder::with_a_tab();
    for mut holder in [ended, before.next_holder()] {
        let tab = holder.tabs.list()[0].number;
        assert_eq!(outcome_in(&holder.asks(close(tab))), Outcome::Accepted);
    }
}

#[test]
fn the_last_tab_that_closes_leaves_none_and_starts_nothing() {
    let (mut holder, tab) = Holder::with_a_tab();
    let reaction = holder.asks(close_that_a_person_confirmed(tab.number));
    assert_eq!(reaction.acts, [Act::Close(tab.agent)]);
    assert_eq!(holder.tabs.list(), []);
}

#[test]
fn of_two_viewers_that_close_the_same_tab_one_is_told_that_it_is_gone() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B"]);
    let first = holder.asks(close_that_a_person_confirmed(numbers[0]));
    let second = holder.is_asked_by(OTHER_VIEWER, close_that_a_person_confirmed(numbers[0]));
    assert_eq!(outcome_in(&first), Outcome::Accepted);
    assert_eq!(
        outcomes_in(&second),
        [(OTHER_VIEWER, refused(Refusal::NoSuchTab))]
    );
    assert_eq!(holder.names(), ["B"]);
}

#[test]
fn each_request_for_a_tab_that_is_gone_changes_nothing() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B"]);
    let tab = numbers[0];
    holder.asks(close_that_a_person_confirmed(tab));
    let before = holder.tabs.list();
    for change in [
        close(tab),
        TabChange::Name {
            tab,
            name: "C".to_owned(),
        },
        TabChange::Move {
            tab,
            place_from_1: 1,
        },
        TabChange::OpenDrawer { tab, room: ROOM },
        TabChange::CloseDrawer { tab },
    ] {
        let reaction = holder.asks(change);
        assert_eq!(outcome_in(&reaction), refused(Refusal::NoSuchTab));
        assert_eq!(reaction.acts, []);
        assert_eq!(holder.tabs.list(), before);
    }
}

#[test]
fn a_viewer_that_waits_for_a_start_is_told_when_the_tab_closes() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.ends(tab.agent, FAILED);
    holder.is_asked_to_start_by(OTHER_VIEWER, tab.agent);
    let reaction = holder.asks(close(tab.number));
    assert_eq!(
        outcomes_in(&reaction),
        [
            (OTHER_VIEWER, refused(Refusal::TerminalUnknown)),
            (VIEWER, Outcome::Accepted),
        ]
    );
    assert_eq!(holder.runs(tab.agent), Reaction::default());
}

#[test]
fn a_drawer_that_still_starts_is_closed_with_its_tab() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.is_asked_by(
        OTHER_VIEWER,
        TabChange::OpenDrawer {
            tab: tab.number,
            room: ROOM,
        },
    );
    let reaction = holder.asks(close_that_a_person_confirmed(tab.number));
    assert_eq!(reaction.acts.len(), 2);
    assert_eq!(
        outcomes_in(&reaction)[0],
        (OTHER_VIEWER, refused(Refusal::TerminalUnknown))
    );
}
