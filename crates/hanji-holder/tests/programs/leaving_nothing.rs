#![cfg(test)]

use std::env;
use std::fs;
use std::process;
use std::thread;
use std::time::Duration;

use hanji_holder::programs::Reason;
use rustix::io::Errno;
use rustix::process::{WaitOptions, wait};

use crate::closing::shell_with;
use crate::holder::{Holder, NUMBERED_PROMPTS, Plan, command, is_there, told_by_ps};

const PAUSE: Duration = Duration::from_millis(5);
const LONG_ENOUGH_TO_END: Duration = Duration::from_millis(300);
const IS_ENDING: char = 'E';

fn open_descriptors() -> usize {
    fs::read_dir("/dev/fd").unwrap().count()
}

fn has_no_child() -> bool {
    matches!(wait(WaitOptions::NOHANG), Err(Errno::CHILD))
}

fn passes_in_a_process_of_its_own(name: &str) {
    let told = process::Command::new(env::current_exe().unwrap())
        .args(["--exact", name, "--ignored", "--test-threads=1"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&told.stdout);
    assert!(told.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
}

#[test]
fn failed_starts_leave_nothing() {
    passes_in_a_process_of_its_own("leaving_nothing::two_hundred_starts_fail");
}

#[test]
fn starts_and_ends_leave_nothing() {
    passes_in_a_process_of_its_own("leaving_nothing::three_hundred_programs_start_and_end");
}

#[test]
fn closed_starts_leave_nothing() {
    passes_in_a_process_of_its_own(
        "leaving_nothing::three_hundred_and_twenty_terminals_are_closed_as_they_start",
    );
}

#[test]
fn a_closed_shell_with_its_program_leaves_nothing() {
    passes_in_a_process_of_its_own("leaving_nothing::a_shell_in_which_a_program_runs_is_closed");
}

#[test]
fn a_failed_start_that_the_system_does_not_end_at_once_leaves_nothing() {
    passes_in_a_process_of_its_own(
        "leaving_nothing::a_shell_whose_output_is_not_read_outlives_its_failed_start",
    );
}

#[test]
#[ignore = "counts the descriptors of its process, so a test beside it runs it alone"]
fn a_shell_in_which_a_program_runs_is_closed() {
    let mut holder = Holder::new(&Plan::named("closed-shell"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let before = open_descriptors();
    let (terminal, program) = shell_with(&mut holder, "exec sleep 1000");
    holder.close(terminal);
    holder.until_nothing_is_open();
    holder.until_it_is_gone(program);
    assert_eq!(open_descriptors(), before);
    assert!(has_no_child());
}

#[test]
#[ignore = "counts the descriptors of its process, so a test beside it runs it alone"]
fn a_shell_whose_output_is_not_read_outlives_its_failed_start() {
    let mut holder = Holder::new(&Plan::named("not-ended-at-once"));
    holder.write_in_the_home(
        ".zshrc",
        "print $$ > ~/shell
         until [[ -e ~/prints ]]; do sleep 0.02; done
         print unread; print > ~/printed; sleep 60\n",
    );
    let before = open_descriptors();
    let marker = holder.home.join("marker");
    let request = holder.request(command(&["/usr/bin/touch", marker.to_str().unwrap()]), "/");
    let terminal = request.terminal;
    holder.start(request);
    let shell = holder.number_in("home/shell");
    holder.write_in_the_home("prints", "");
    while !holder.home.join("printed").exists() {
        thread::sleep(PAUSE);
    }
    holder.set_the_clock_ahead(Duration::from_secs(10));
    assert_eq!(holder.reason_of(terminal), Some(Reason::StartTimedOut));
    thread::sleep(LONG_ENOUGH_TO_END);
    assert!(told_by_ps(shell, "stat").contains(IS_ENDING));
    assert_eq!(holder.programs.pseudo_terminals(), 1);

    holder.until_nothing_is_open();
    holder.until_it_is_gone(shell);
    assert!(!marker.exists());
    assert_eq!(open_descriptors(), before);
    assert!(has_no_child());
}

#[test]
#[ignore = "counts the descriptors of its process, so a test beside it runs it alone"]
fn two_hundred_starts_fail() {
    let mut holder = Holder::new(&Plan::named("many-failed-starts"));
    let before = open_descriptors();
    for _ in 0..200 {
        let terminal = holder.begin(command(&["no-such-agent"]));
        holder.until_it_failed(terminal);
    }
    holder.until_nothing_is_open();
    assert_eq!(open_descriptors(), before);
    assert!(has_no_child());
}

#[test]
#[ignore = "counts the descriptors of its process, so a test beside it runs it alone"]
fn three_hundred_programs_start_and_end() {
    let mut holder = Holder::new(&Plan::named("many-ends"));
    let before = open_descriptors();
    for _ in 0..300 {
        let terminal = holder.begin(command(&["/usr/bin/true"]));
        holder.until_it_ended(terminal);
    }
    assert_eq!(open_descriptors(), before);
    assert!(has_no_child());
}

#[test]
#[ignore = "counts the descriptors of its process, so a test beside it runs it alone"]
fn three_hundred_and_twenty_terminals_are_closed_as_they_start() {
    let mut holder = Holder::new(&Plan::named("many-closed-starts"));
    let before = open_descriptors();
    let mut processes = Vec::new();
    for start in 0..320 {
        let terminal = holder.begin(command(&["sleep", "60"]));
        processes.extend(holder.programs.process_of(terminal));
        holder.go_on_for(Duration::from_millis(start % 51));
        holder.close(terminal);
    }
    holder.set_the_clock_ahead(Duration::from_secs(6));
    holder.until_nothing_is_open();
    assert_eq!(processes.len(), 320);
    assert!(processes.into_iter().all(|process| !is_there(process)));
    assert_eq!(open_descriptors(), before);
    assert!(has_no_child());
}
