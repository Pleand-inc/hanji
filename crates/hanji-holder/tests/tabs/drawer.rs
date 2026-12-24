#![cfg(test)]

use std::time::Duration;

use hanji_holder::programs::{End, Wanted};
use hanji_holder::tabs::{Act, Reaction, StartFailure};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{Room, Size, TabNumber};
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::State;

use crate::holder::{
    FAILED, Holder, KILLED, LEFT_BY_THE_PERSON, OTHER_VIEWER, ROOM, VIEWER, outcome_in,
    outcomes_in, refused, start_in, terminal_started_in,
};

const LONGEST_FAILURE_AT_THE_START: Duration = Duration::from_secs(2);
const LONGER_THAN_A_FAILURE_AT_THE_START: Duration = Duration::from_millis(2_001);

fn open(tab: TabNumber) -> TabChange {
    TabChange::OpenDrawer { tab, room: ROOM }
}

fn close(tab: TabNumber) -> TabChange {
    TabChange::CloseDrawer { tab }
}

fn ends_after(holder: &mut Holder, time: Duration, end: End) -> Reaction {
    let drawer = holder.tabs.list()[0].drawer.unwrap();
    holder.time_passes(time);
    holder.ends(drawer, end)
}

#[test]
fn the_first_opening_starts_a_shell_in_the_folder_of_the_tab() {
    let (mut holder, tab) = Holder::with_a_tab();
    let room = Room {
        size: Size {
            columns: 200,
            rows: 20,
        },
        ..ROOM
    };
    let asked = holder.asks(TabChange::OpenDrawer {
        tab: tab.number,
        room,
    });
    let start = start_in(&asked);
    assert_eq!(start.wanted, Wanted::DrawerShell);
    assert_eq!(start.folder, "~/work");
    assert_eq!(start.room.rows, 20);
    assert!(!asked.list_changed);
    assert_eq!(holder.tab(tab.number), tab);

    let terminal = terminal_started_in(&asked);
    let runs = holder.runs(terminal);
    assert_eq!(outcome_in(&runs), Outcome::Accepted);
    assert!(runs.list_changed);
    let shown = holder.tab(tab.number);
    assert_eq!(shown.drawer, Some(terminal));
    assert!(shown.drawer_is_open);
}

#[test]
fn two_viewers_that_open_a_drawer_at_the_same_time_start_one_shell() {
    let (mut holder, tab) = Holder::with_a_tab();
    let first = holder.asks(open(tab.number));
    let second = holder.is_asked_by(OTHER_VIEWER, open(tab.number));
    assert_eq!(second.acts, []);
    assert_eq!(
        outcomes_in(&holder.runs(terminal_started_in(&first))),
        [
            (VIEWER, Outcome::Accepted),
            (OTHER_VIEWER, Outcome::Accepted),
        ]
    );
}

#[test]
fn a_tab_whose_drawer_was_never_opened_gets_no_shell() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.ends(tab.agent, KILLED);
    holder.starts(tab.agent);
    assert_eq!(holder.tab(tab.number).drawer, None);
}

#[test]
fn a_drawer_whose_shell_cannot_start_stays_closed() {
    let failures = [
        (
            StartFailure::FolderMissing,
            Refusal::FolderMissing {
                folder: "~/work".to_owned(),
            },
        ),
        (StartFailure::NoTerminal, Refusal::NoTerminal),
        (StartFailure::NoMemory, Refusal::NoMemory),
        (StartFailure::ShellNotStarted, Refusal::ShellNotStarted),
        (StartFailure::StartTimedOut, Refusal::StartTimedOut),
    ];
    for (failure, refusal) in failures {
        let (mut holder, tab) = Holder::with_a_tab();
        let asked = holder.asks(open(tab.number));
        let reaction = holder.fails_to_start(terminal_started_in(&asked), failure);
        assert_eq!(outcome_in(&reaction), refused(refusal));
        assert!(!reaction.list_changed);
        assert_eq!(reaction.terminals_changed, []);
        assert_eq!(holder.tabs.list(), std::slice::from_ref(&tab));
        start_in(&holder.asks(open(tab.number)));
    }
}

#[test]
fn closing_a_drawer_ends_nothing_and_opening_it_shows_the_same_shell() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    let closed = holder.asks(close(tab.number));
    assert_eq!(outcome_in(&closed), Outcome::Accepted);
    assert_eq!(closed.acts, []);
    assert!(closed.list_changed);
    let shown = holder.tab(tab.number);
    assert!(!shown.drawer_is_open);
    assert_eq!(shown.drawer, tab.drawer);
    assert_eq!(
        holder.tabs.state_of(tab.drawer.unwrap()),
        Some(State::Running)
    );

    let opened = holder.is_asked_by(OTHER_VIEWER, open(tab.number));
    assert_eq!(outcome_in(&opened), Outcome::Accepted);
    assert_eq!(opened.acts, []);
    assert!(opened.list_changed);
    assert_eq!(holder.tabs.list(), [tab]);
}

#[test]
fn a_request_for_the_drawer_as_it_is_changes_nothing() {
    let (mut opened, tab) = Holder::with_an_open_drawer();
    let (mut without, other) = Holder::with_a_tab();
    for reaction in [
        opened.asks(open(tab.number)),
        without.asks(close(other.number)),
    ] {
        assert_eq!(outcome_in(&reaction), Outcome::Accepted);
        assert!(!reaction.list_changed);
        assert_eq!(reaction.acts, []);
    }
}

#[test]
fn a_drawer_closes_when_its_shell_ends_and_the_next_opening_starts_a_new_one() {
    let ends = [
        (LONGER_THAN_A_FAILURE_AT_THE_START, FAILED),
        (LONGER_THAN_A_FAILURE_AT_THE_START, KILLED),
        (Duration::ZERO, LEFT_BY_THE_PERSON),
    ];
    for (time, end) in ends {
        let (mut holder, tab) = Holder::with_an_open_drawer();
        let shell = tab.drawer.unwrap();
        let reaction = ends_after(&mut holder, time, end);
        assert!(reaction.list_changed);
        assert_eq!(reaction.acts, [Act::Close(shell)]);
        let shown = holder.tab(tab.number);
        assert_eq!(shown.drawer, None);
        assert!(!shown.drawer_is_open);
        assert_ne!(holder.opens_the_drawer(tab.number), shell);
    }
}

#[test]
fn a_shell_that_ends_in_a_closed_drawer_is_gone() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    holder.asks(close(tab.number));
    ends_after(&mut holder, Duration::ZERO, KILLED);
    assert_eq!(holder.tab(tab.number).drawer, None);
}

#[test]
fn a_drawer_stays_open_when_its_shell_fails_at_the_start() {
    for end in [FAILED, KILLED] {
        let (mut holder, tab) = Holder::with_an_open_drawer();
        let shell = tab.drawer.unwrap();
        let reaction = ends_after(&mut holder, LONGEST_FAILURE_AT_THE_START, end);
        assert_eq!(reaction.terminals_changed, [shell]);
        assert_eq!(reaction.acts, []);
        assert_eq!(holder.tabs.list(), [tab]);
        assert!(matches!(holder.tabs.state_of(shell), Some(State::Ended(_))));
    }
}

#[test]
fn a_start_runs_a_new_shell_in_a_drawer_whose_shell_failed() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    let shell = tab.drawer.unwrap();
    ends_after(&mut holder, Duration::ZERO, FAILED);
    let asked = holder.asks_to_start(shell);
    assert_eq!(start_in(&asked).wanted, Wanted::DrawerShell);
    assert_eq!(start_in(&asked).folder, "~/work");
    assert_eq!(terminal_started_in(&asked), shell);
    assert_eq!(outcome_in(&holder.runs(shell)), Outcome::Accepted);
    assert_eq!(holder.tabs.state_of(shell), Some(State::Running));
}

#[test]
fn a_drawer_whose_shell_failed_twice_stays_open() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    let shell = tab.drawer.unwrap();
    ends_after(&mut holder, Duration::ZERO, FAILED);
    holder.asks_to_start(shell);
    let reaction = holder.fails_to_start(shell, StartFailure::NoTerminal);
    assert_eq!(outcome_in(&reaction), refused(Refusal::NoTerminal));
    assert_eq!(reaction.terminals_changed, [shell]);
    assert_eq!(holder.tabs.list(), [tab]);
}

#[test]
fn closing_a_drawer_whose_shell_failed_drops_what_it_showed() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    let shell = tab.drawer.unwrap();
    ends_after(&mut holder, Duration::ZERO, FAILED);
    let reaction = holder.asks(close(tab.number));
    assert_eq!(reaction.acts, [Act::Close(shell)]);
    assert!(reaction.list_changed);
    assert_eq!(holder.tab(tab.number).drawer, None);
    assert_ne!(holder.opens_the_drawer(tab.number), shell);
}
