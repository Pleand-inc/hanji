#![cfg(test)]

use hanji_holder::programs::{Answer, Reason};

use crate::holder::{Holder, Plan, command};

#[test]
fn a_second_start_within_the_first_begins_no_second_program() {
    let mut holder = Holder::new(&Plan::named("two-starts"));
    let request = holder.request(command(&["sleep", "60"]), "/usr/share");
    let terminal = request.terminal;
    assert!(matches!(holder.start(request.clone()), Answer::Begun(_)));
    assert_eq!(holder.start(request), Answer::AlreadyStarting);
    assert_eq!(holder.programs.pseudo_terminals(), 1);
    holder.until_it_runs(terminal);
}

#[test]
fn a_second_start_within_one_that_fails_begins_no_program() {
    let mut holder = Holder::new(&Plan::named("two-failed-starts"));
    let request = holder.request(command(&["no-such-agent"]), "/usr/share");
    let terminal = request.terminal;
    holder.start(request.clone());
    assert_eq!(holder.start(request), Answer::AlreadyStarting);
    assert_eq!(holder.until_it_failed(terminal), Reason::CommandMissing);
    holder.until_nothing_is_open();
    assert_eq!(holder.happened.len(), 1);
}

#[test]
fn a_start_of_a_terminal_that_runs_leaves_its_program() {
    let mut holder = Holder::new(&Plan::named("start-of-a-running-one"));
    let request = holder.request(command(&["sleep", "60"]), "/usr/share");
    let terminal = request.terminal;
    holder.start(request.clone());
    holder.until_it_runs(terminal);
    let process = holder.programs.process_of(terminal);
    assert_eq!(holder.start(request), Answer::AlreadyRunning);
    assert_eq!(holder.programs.process_of(terminal), process);
    assert_eq!(holder.programs.pseudo_terminals(), 1);
}
