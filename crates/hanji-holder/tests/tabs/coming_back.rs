#![cfg(test)]

use hanji_holder::records::{Program, Records};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::State;

use crate::holder::{
    Holder, OTHER_VIEWER, claude_that_can_resume, line_started_in, outcome_in, outcomes_in,
    refused, terminal_started_in,
};

fn holder_with_three_tabs_at_work() -> Holder {
    let (mut holder, numbers) = Holder::with_tabs_named(&["로그인", "결제"]);
    holder.opens_the_drawer(numbers[1]);
    let third = holder.opens(claude_that_can_resume());
    let agent = holder.tab(third).agent;
    holder.agent_reports_the_session(agent, "s1");
    holder.sees_the_title(agent, "✳ Fix the login");
    holder
}

#[test]
fn the_next_holder_has_the_tabs_as_they_were_kept() {
    let holder = holder_with_three_tabs_at_work();
    let next = holder.next_holder();
    assert_eq!(next.names(), ["로그인", "결제", "Fix the login"]);
    assert_eq!(
        next.tabs.records(Vec::new()),
        holder.tabs.records(Vec::new())
    );
}

#[test]
fn each_tab_that_came_back_is_off_without_a_drawer() {
    let next = holder_with_three_tabs_at_work().next_holder();
    let tabs = next.tabs.list();
    assert!(
        tabs.iter()
            .all(|tab| tab.drawer.is_none() && !tab.drawer_is_open && !tab.last_report_was_seen)
    );
    let states: Vec<_> = next
        .tabs
        .terminals()
        .into_iter()
        .map(|(_, state)| state)
        .collect();
    assert_eq!(states, [State::NotStarted; 3]);
}

#[test]
fn a_tab_that_came_back_keeps_its_number_and_a_new_one_gets_another() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B"]);
    holder.asks(TabChange::Close {
        tab: numbers[1],
        is_confirmed: true,
    });
    let mut next = holder.next_holder();
    let new = next.opens(claude_that_can_resume());
    assert_eq!(next.tabs.list()[0].number, numbers[0]);
    assert!(!numbers.contains(&new));
}

#[test]
fn a_holder_without_its_records_gives_no_number_again() {
    let mut holder = Holder::with(hanji_holder::tabs::Tabs::after_the_last_holder(Records {
        highest_tab_number: 7,
        ..Records::default()
    }));
    assert_eq!(holder.opens(claude_that_can_resume()).0, 8);
}

#[test]
fn the_programs_are_kept_beside_the_tabs() {
    let (holder, _) = Holder::with_a_tab();
    let programs = vec![Program {
        process: 4_321,
        started: "Tue Dec 22 07:25:11 2026".to_owned(),
        agent_of: Some(1),
    }];
    assert_eq!(holder.tabs.records(programs.clone()).programs, programs);
}

#[test]
fn a_request_starts_the_agent_of_its_tab_alone() {
    let (holder, _) = Holder::with_tabs_named(&["A", "B", "C"]);
    let mut next = holder.next_holder();
    let agents: Vec<_> = next.tabs.list().iter().map(|tab| tab.agent).collect();
    let asked = next.asks_to_start(agents[2]);
    assert_eq!(terminal_started_in(&asked), agents[2]);
    assert_eq!(line_started_in(&asked), "claude");
    next.runs(agents[2]);
    let states: Vec<_> = next
        .tabs
        .terminals()
        .into_iter()
        .map(|(_, state)| state)
        .collect();
    assert_eq!(
        states,
        [State::NotStarted, State::NotStarted, State::Running]
    );
}

#[test]
fn one_agent_that_cannot_start_holds_up_no_other() {
    let (holder, _) = Holder::with_tabs_named(&["A", "B", "C"]);
    let mut next = holder.next_holder();
    let agents: Vec<_> = next.tabs.list().iter().map(|tab| tab.agent).collect();
    for agent in &agents {
        next.asks_to_start(*agent);
    }
    next.runs(agents[0]);
    next.fails_to_start(agents[1], hanji_holder::tabs::StartFailure::FolderMissing);
    next.runs(agents[2]);
    let states: Vec<_> = next
        .tabs
        .terminals()
        .into_iter()
        .map(|(_, state)| state)
        .collect();
    assert_eq!(states, [State::Running, State::NotStarted, State::Running]);
}

#[test]
fn two_viewers_that_show_a_tab_that_is_off_start_one_program() {
    let (holder, _) = Holder::with_a_tab();
    let mut next = holder.next_holder();
    let agent = next.tabs.list()[0].agent;
    next.asks_to_start(agent);
    assert_eq!(next.is_asked_to_start_by(OTHER_VIEWER, agent).acts, []);
    let outcomes = outcomes_in(&next.runs(agent));
    assert_eq!(outcomes.len(), 2);
    assert!(
        outcomes
            .iter()
            .all(|(_, outcome)| *outcome == Outcome::Accepted)
    );
}

#[test]
fn a_terminal_that_no_tab_has_is_not_started() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.asks(TabChange::Close {
        tab: tab.number,
        is_confirmed: true,
    });
    let reaction = holder.asks_to_start(tab.agent);
    assert_eq!(outcome_in(&reaction), refused(Refusal::TerminalUnknown));
    assert_eq!(reaction.acts, []);
}
