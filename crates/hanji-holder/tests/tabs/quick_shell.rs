#![cfg(test)]

use hanji_holder::programs::Wanted;
use hanji_holder::tabs::StartFailure;
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::terminal::{End, State};

use crate::holder::{
    Holder, LEFT_BY_THE_PERSON, OTHER_VIEWER, ROOM, VIEWER, outcome_in, outcomes_in, refused,
    start_in, terminal_started_in,
};

#[test]
fn the_first_request_starts_a_shell_in_the_home_folder_and_is_accepted_once_it_runs() {
    let mut holder = Holder::without_a_tab();
    let asked = holder.is_asked_for_the_quick_shell_by(VIEWER);
    let start = start_in(&asked);
    assert_eq!(start.wanted, Wanted::DrawerShell);
    assert_eq!(start.folder, "~/");
    assert_eq!(start.room.columns, ROOM.size.columns);
    assert_eq!(asked.answers, []);

    let terminal = terminal_started_in(&asked);
    let runs = holder.runs(terminal);
    assert_eq!(outcome_in(&runs), Outcome::AcceptedWithTerminal(terminal));
    assert_eq!(runs.terminals_changed, [terminal]);
}

#[test]
fn two_requests_at_one_moment_start_one_shell_and_get_its_terminal() {
    let mut holder = Holder::without_a_tab();
    let first = holder.is_asked_for_the_quick_shell_by(VIEWER);
    let second = holder.is_asked_for_the_quick_shell_by(OTHER_VIEWER);
    assert_eq!(second.acts, []);
    let terminal = terminal_started_in(&first);
    assert_eq!(
        outcomes_in(&holder.runs(terminal)),
        [
            (VIEWER, Outcome::AcceptedWithTerminal(terminal)),
            (OTHER_VIEWER, Outcome::AcceptedWithTerminal(terminal)),
        ]
    );
}

#[test]
fn a_request_while_the_shell_runs_starts_nothing_and_gets_its_terminal() {
    let mut holder = Holder::without_a_tab();
    let terminal = holder.opens_the_quick_shell();
    let asked = holder.is_asked_for_the_quick_shell_by(OTHER_VIEWER);
    assert_eq!(asked.acts, []);
    assert_eq!(outcome_in(&asked), Outcome::AcceptedWithTerminal(terminal));
}

#[test]
fn a_shell_that_ended_stays_until_a_request_starts_another() {
    let mut holder = Holder::without_a_tab();
    let terminal = holder.opens_the_quick_shell();
    let ended = holder.ends(terminal, LEFT_BY_THE_PERSON);
    assert_eq!(ended.acts, []);
    assert_eq!(ended.terminals_changed, [terminal]);
    let end = Some(State::Ended(End::Status(0)));
    assert_eq!(holder.tabs.state_of(terminal), end);

    let asked = holder.is_asked_for_the_quick_shell_by(VIEWER);
    let started = terminal_started_in(&asked);
    assert_eq!(holder.tabs.state_of(started), Some(State::Starting));
    let runs = holder.runs(started);
    assert_eq!(outcome_in(&runs), Outcome::AcceptedWithTerminal(started));
}

#[test]
fn a_shell_that_cannot_start_leaves_the_holder_as_it_was() {
    let failures = [
        (
            StartFailure::FolderMissing,
            Refusal::FolderMissing {
                folder: "~/".to_owned(),
            },
        ),
        (StartFailure::NoTerminal, Refusal::NoTerminal),
    ];
    for (failure, refusal) in failures {
        let mut holder = Holder::without_a_tab();
        let asked = holder.is_asked_for_the_quick_shell_by(VIEWER);
        let reaction = holder.fails_to_start(terminal_started_in(&asked), failure);
        assert_eq!(outcome_in(&reaction), refused(refusal.clone()));
        assert_eq!(reaction.terminals_changed, []);
        assert_eq!(holder.tabs.quick_terminal(), None);

        let terminal = holder.opens_the_quick_shell();
        holder.ends(terminal, LEFT_BY_THE_PERSON);
        let end = holder.tabs.state_of(terminal);
        holder.is_asked_for_the_quick_shell_by(VIEWER);
        let reaction = holder.fails_to_start(terminal, failure);
        assert_eq!(outcome_in(&reaction), refused(refusal));
        assert_eq!(holder.tabs.state_of(terminal), end);
    }
}

#[test]
fn the_quick_shell_belongs_to_no_tab_and_is_in_no_record() {
    let (mut holder, tab) = Holder::with_a_tab();
    let records = holder.tabs.records(Vec::new());
    let asked = holder.is_asked_for_the_quick_shell_by(VIEWER);
    let terminal = terminal_started_in(&asked);
    let runs = holder.runs(terminal);
    for reaction in [asked, runs] {
        assert!(!reaction.list_changed);
        assert_eq!(reaction.saving, None);
    }
    assert_eq!(holder.tabs.list(), std::slice::from_ref(&tab));
    assert_eq!(holder.tabs.terminals(), [(tab.agent, State::Running)]);
    assert_eq!(holder.tabs.records(Vec::new()), records);
    assert_eq!(holder.next_holder().tabs.quick_terminal(), None);
}

#[test]
fn a_start_for_the_terminal_of_the_quick_shell_is_of_an_unknown_terminal() {
    let mut holder = Holder::without_a_tab();
    let terminal = holder.opens_the_quick_shell();
    holder.ends(terminal, LEFT_BY_THE_PERSON);
    assert_eq!(
        outcome_in(&holder.asks_to_start(terminal)),
        refused(Refusal::TerminalUnknown)
    );
}
