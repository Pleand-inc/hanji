#![cfg(test)]

use hanji_holder::programs::{self, Happened, Reason};
use hanji_holder::tabs::{Reaction, Saving, StartFailure};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::terminal::State;

use crate::holder::{
    Holder, OTHER_VIEWER, VIEWER, claude_that_can_resume, command, line_started_in, opening_with,
    outcome_in, outcomes_in, refused, start_in, terminal_started_in,
};

fn first_tab() -> Opening {
    Opening {
        only_when_there_is_none: true,
        ..opening_with("claude")
    }
}

fn failure_of_an_opening(holder: &mut Holder, failure: StartFailure) -> Reaction {
    let reaction = holder.asks(TabChange::Open(opening_with("claud")));
    holder.fails_to_start(terminal_started_in(&reaction), failure)
}

#[test]
fn a_new_tab_runs_the_start_command_in_the_folder_of_the_request() {
    let mut holder = Holder::without_a_tab();
    let reaction = holder.asks(TabChange::Open(claude_that_can_resume()));
    assert_eq!(line_started_in(&reaction), "claude");
    let start = start_in(&reaction);
    assert_eq!(start.folder, "~/work");
    assert_eq!(
        start.room,
        programs::Room {
            columns: 200,
            rows: 50,
            cell_width: 8,
            cell_height: 16,
        }
    );
}

#[test]
fn a_viewer_that_asks_for_another_command_gets_that_one() {
    let (mut holder, _) = Holder::with_a_tab();
    let reaction = holder.is_asked_by(OTHER_VIEWER, TabChange::Open(opening_with("codex")));
    assert_eq!(line_started_in(&reaction), "codex");
}

#[test]
fn a_tab_keeps_the_folder_and_the_commands_it_was_opened_with() {
    let (mut holder, _) = Holder::with_a_tab();
    holder.opens(Opening {
        folder: "~/other".to_owned(),
        resume: Some(command("codex resume {session}")),
        ..opening_with("codex")
    });
    let kept: Vec<_> = holder
        .tabs
        .records(Vec::new())
        .tabs
        .into_iter()
        .map(|tab| (tab.folder, tab.start_command, tab.resume_command.unwrap()))
        .collect();
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(
        kept,
        [
            (
                "~/work".to_owned(),
                words("claude"),
                words("claude --resume {session}")
            ),
            (
                "~/other".to_owned(),
                words("codex"),
                words("codex resume {session}")
            ),
        ]
    );
}

#[test]
fn a_new_tab_goes_to_the_end() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B", "C"]);
    let new = holder.opens(opening_with("claude"));
    let order: Vec<_> = holder.tabs.list().iter().map(|tab| tab.number).collect();
    assert_eq!(order, [numbers, vec![new]].concat());
}

#[test]
fn a_new_tab_is_in_the_list_once_its_command_runs() {
    let (mut holder, _) = Holder::with_tabs_named(&["A", "B", "C"]);
    let asked = holder.asks(TabChange::Open(opening_with("claude")));
    let terminal = terminal_started_in(&asked);
    assert!(!asked.list_changed);
    assert_eq!(asked.answers, []);
    assert_eq!(holder.names(), ["A", "B", "C"]);
    assert_eq!(holder.tabs.state_of(terminal), None);

    let runs = holder.runs(terminal);
    let new = holder.tabs.list().pop().unwrap();
    assert!(runs.list_changed);
    assert_eq!(runs.terminals_changed, [terminal]);
    assert_eq!(runs.saving, Some(Saving::BeforeTheAnswers));
    assert_eq!(outcome_in(&runs), Outcome::AcceptedWithTab(new.number));
    assert_eq!(new.agent, terminal);
    assert_eq!(holder.tabs.state_of(terminal), Some(State::Running));
}

#[test]
fn an_opening_that_fails_names_its_reason_and_leaves_no_tab() {
    let reasons = [
        (
            StartFailure::FolderMissing,
            Refusal::FolderMissing {
                folder: "~/work".to_owned(),
            },
        ),
        (
            StartFailure::CommandMissing,
            Refusal::CommandMissing {
                program: "claud".to_owned(),
            },
        ),
        (StartFailure::NoTerminal, Refusal::NoTerminal),
        (StartFailure::NoMemory, Refusal::NoMemory),
        (StartFailure::ShellNotStarted, Refusal::ShellNotStarted),
        (StartFailure::StartTimedOut, Refusal::StartTimedOut),
        (StartFailure::SizeRefused, Refusal::SizeRefused),
    ];
    for (failure, refusal) in reasons {
        let (mut holder, _) = Holder::with_tabs_named(&["로그인", "결제"]);
        let reaction = failure_of_an_opening(&mut holder, failure);
        assert_eq!(outcome_in(&reaction), refused(refusal));
        assert!(!reaction.list_changed);
        assert_eq!(reaction.saving, None);
        assert_eq!(holder.names(), ["로그인", "결제"]);
    }
}

#[test]
fn each_reason_of_the_programs_is_taken_over() {
    let reasons = [
        (Reason::FolderMissing, StartFailure::FolderMissing),
        (Reason::CommandMissing, StartFailure::CommandMissing),
        (Reason::ShellNotStarted, StartFailure::ShellNotStarted),
        (Reason::StartTimedOut, StartFailure::StartTimedOut),
        (Reason::NoTerminal, StartFailure::NoTerminal),
    ];
    for (reason, failure) in reasons {
        assert_eq!(StartFailure::from(reason), failure);
    }
}

#[test]
fn a_program_that_runs_after_its_opening_failed_makes_no_tab() {
    let mut holder = Holder::without_a_tab();
    let asked = holder.asks(TabChange::Open(opening_with("claude")));
    let terminal = terminal_started_in(&asked);
    let not_started = Happened::NotStarted {
        terminal: programs::TerminalNumber(terminal.0),
        reason: Reason::StartTimedOut,
    };
    let failed = holder.tabs.happened(&not_started, holder.now);
    assert_eq!(outcome_in(&failed), refused(Refusal::StartTimedOut));
    assert_eq!(holder.runs(terminal), Reaction::default());
    assert_eq!(holder.tabs.list(), []);
}

#[test]
fn there_are_sixty_four_tabs_at_most() {
    let mut holder = Holder::without_a_tab();
    for _ in 0..63 {
        holder.opens(opening_with("claude"));
    }
    holder.asks(TabChange::Open(opening_with("claude")));
    let reaction = holder.asks(TabChange::Open(opening_with("claude")));
    assert_eq!(outcome_in(&reaction), refused(Refusal::TooManyTabs));
    assert_eq!(reaction.acts, []);
}

#[test]
fn the_first_tab_is_opened_when_there_is_none() {
    let (holder, _) = Holder::with_a_tab_of(first_tab());
    assert_eq!(holder.tabs.list().len(), 1);
}

#[test]
fn two_viewers_that_ask_for_the_first_tab_get_the_same_one() {
    let mut holder = Holder::without_a_tab();
    let first = holder.asks(TabChange::Open(first_tab()));
    let second = holder.is_asked_by(OTHER_VIEWER, TabChange::Open(first_tab()));
    assert_eq!(second, Reaction::default());
    let runs = holder.runs(terminal_started_in(&first));
    let [tab] = holder.tabs.list().try_into().unwrap();
    assert_eq!(
        outcomes_in(&runs),
        [
            (VIEWER, Outcome::AcceptedWithTab(tab.number)),
            (OTHER_VIEWER, Outcome::AcceptedWithTab(tab.number)),
        ]
    );
}

#[test]
fn a_viewer_that_asks_for_the_first_tab_gets_the_one_that_another_opens_with_a_key() {
    let mut holder = Holder::without_a_tab();
    let opened = holder.asks(TabChange::Open(opening_with("claude")));
    let asked = holder.is_asked_by(OTHER_VIEWER, TabChange::Open(first_tab()));
    assert_eq!(asked, Reaction::default());
    let runs = holder.runs(terminal_started_in(&opened));
    let [tab] = holder.tabs.list().try_into().unwrap();
    assert_eq!(
        outcomes_in(&runs),
        [
            (VIEWER, Outcome::AcceptedWithTab(tab.number)),
            (OTHER_VIEWER, Outcome::AcceptedWithTab(tab.number)),
        ]
    );
}

#[test]
fn two_viewers_that_wait_for_a_first_tab_that_fails_get_the_same_reason() {
    let mut holder = Holder::without_a_tab();
    let first = holder.asks(TabChange::Open(first_tab()));
    holder.is_asked_by(OTHER_VIEWER, TabChange::Open(first_tab()));
    let failed = holder.fails_to_start(terminal_started_in(&first), StartFailure::NoTerminal);
    assert_eq!(
        outcomes_in(&failed),
        [
            (VIEWER, refused(Refusal::NoTerminal)),
            (OTHER_VIEWER, refused(Refusal::NoTerminal)),
        ]
    );
}

#[test]
fn the_first_tab_is_not_opened_beside_another() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B"]);
    let reaction = holder.asks(TabChange::Open(first_tab()));
    assert_eq!(outcome_in(&reaction), Outcome::AcceptedWithTab(numbers[0]));
    assert_eq!(reaction.acts, []);
    assert_eq!(holder.names(), ["A", "B"]);
}

#[test]
fn a_tab_has_one_agent_terminal_and_no_drawer_before_one_was_opened() {
    let (holder, tab) = Holder::with_a_tab();
    assert_eq!(tab.drawer, None);
    assert_eq!(holder.tabs.terminals(), [(tab.agent, State::Running)]);
}

#[test]
fn every_terminal_belongs_to_one_tab() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B"]);
    for number in numbers {
        holder.opens_the_drawer(number);
    }
    let mut terminals: Vec<_> = holder
        .tabs
        .list()
        .into_iter()
        .flat_map(|tab| [tab.agent, tab.drawer.unwrap()])
        .collect();
    terminals.sort_unstable();
    terminals.dedup();
    assert_eq!(terminals.len(), 4);
    assert_eq!(holder.tabs.terminals().len(), 4);
}
