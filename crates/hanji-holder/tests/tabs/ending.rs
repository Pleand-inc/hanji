#![cfg(test)]

use hanji_holder::programs;
use hanji_holder::tabs::StartFailure;
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::terminal::{End, State};

use crate::holder::{
    Holder, KILLED, LEFT_BY_THE_PERSON, OTHER_VIEWER, VIEWER, line_started_in, outcome_in,
    outcomes_in, refused, start_in,
};

#[test]
fn a_tab_stays_as_it_was_when_its_agent_ends() {
    let ends = [
        (LEFT_BY_THE_PERSON, End::Status(0)),
        (KILLED, End::Signal(9)),
        (programs::End::Status(3), End::Status(3)),
    ];
    for (end, told) in ends {
        let (mut holder, numbers) = Holder::with_tabs_named(&["A", "로그인", "C"]);
        let drawer = holder.opens_the_drawer(numbers[1]);
        let before = holder.tabs.list();
        let agent = before[1].agent;
        let reaction = holder.ends(agent, end);
        assert_eq!(reaction.terminals_changed, [agent]);
        assert_eq!(reaction.acts, []);
        assert_eq!(holder.tabs.list(), before);
        assert_eq!(holder.tabs.state_of(agent), Some(State::Ended(told)));
        assert_eq!(holder.tabs.state_of(drawer), Some(State::Running));
    }
}

#[test]
fn a_start_runs_the_agent_of_an_ended_tab_again() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    let asked = holder.asks_to_start(tab.agent);
    assert_eq!(line_started_in(&asked), "claude");
    assert_eq!(start_in(&asked).folder, "~/work");
    assert_eq!(asked.terminals_changed, [tab.agent]);
    assert_eq!(holder.tabs.state_of(tab.agent), Some(State::Starting));
    let runs = holder.runs(tab.agent);
    assert_eq!(outcome_in(&runs), Outcome::Accepted);
    assert_eq!(runs.terminals_changed, [tab.agent]);
    assert_eq!(holder.tabs.state_of(tab.agent), Some(State::Running));
    assert_eq!(holder.tabs.list(), [tab]);
}

#[test]
fn two_viewers_that_start_an_agent_at_the_same_time_start_one_program() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.asks_to_start(tab.agent);
    let second = holder.is_asked_to_start_by(OTHER_VIEWER, tab.agent);
    assert_eq!(second.acts, []);
    assert_eq!(second.answers, []);
    assert_eq!(
        outcomes_in(&holder.runs(tab.agent)),
        [
            (VIEWER, Outcome::Accepted),
            (OTHER_VIEWER, Outcome::Accepted),
        ]
    );
}

#[test]
fn an_agent_that_runs_is_not_started() {
    let (mut holder, tab) = Holder::with_a_tab();
    let reaction = holder.asks_to_start(tab.agent);
    assert_eq!(outcome_in(&reaction), refused(Refusal::AlreadyRunning));
    assert_eq!(reaction.acts, []);
}

#[test]
fn a_tab_whose_agent_cannot_start_stays_as_it_was() {
    let failures = [
        (
            StartFailure::FolderMissing,
            Refusal::FolderMissing {
                folder: "~/work".to_owned(),
            },
        ),
        (
            StartFailure::CommandMissing,
            Refusal::CommandMissing {
                program: "claude".to_owned(),
            },
        ),
        (StartFailure::NoTerminal, Refusal::NoTerminal),
        (StartFailure::NoMemory, Refusal::NoMemory),
        (StartFailure::ShellNotStarted, Refusal::ShellNotStarted),
        (StartFailure::StartTimedOut, Refusal::StartTimedOut),
    ];
    for (failure, refusal) in failures {
        let (mut ended, tab) = Holder::with_a_tab();
        ended.ends(tab.agent, KILLED);
        let off = Holder::with_a_tab().0.next_holder();
        for mut holder in [ended, off] {
            let agent = holder.tabs.list()[0].agent;
            let state = holder.tabs.state_of(agent);
            let records = holder.tabs.records(Vec::new());
            holder.asks_to_start(agent);
            let reaction = holder.fails_to_start(agent, failure);
            assert_eq!(outcome_in(&reaction), refused(refusal.clone()));
            assert_eq!(reaction.terminals_changed, [agent]);
            assert_eq!(holder.tabs.state_of(agent), state);
            assert_eq!(holder.tabs.records(Vec::new()), records);
        }
    }
}

#[test]
fn an_agent_that_could_not_start_is_started_by_the_next_request() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.ends(tab.agent, KILLED);
    holder.asks_to_start(tab.agent);
    holder.fails_to_start(tab.agent, StartFailure::FolderMissing);
    holder.starts(tab.agent);
    assert_eq!(holder.tabs.state_of(tab.agent), Some(State::Running));
}
