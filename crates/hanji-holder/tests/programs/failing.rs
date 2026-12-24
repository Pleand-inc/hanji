#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_holder::programs::{Answer, End, Reason, Wanted};

use crate::holder::{Holder, NUMBERED_PROMPTS, Plan, command, is_there, lines_of};

const QUESTION: &str = "read \"answer?What is your name? \"\nprint \"hello $answer\"\n";
const LONGEST_START: Duration = Duration::from_secs(10);

#[test]
fn a_startup_file_of_a_drawer_may_wait_for_an_answer() {
    let mut holder = Holder::new(&Plan::named("question-of-a-drawer"));
    holder.write_in_the_home(".zshrc", &format!("{QUESTION}{NUMBERED_PROMPTS}"));
    let terminal = holder.run(Wanted::DrawerShell);
    holder.until_it_shows(terminal, "What is your name?");
    holder.set_the_clock_ahead(Duration::from_secs(20));
    holder.send(terminal, b"ada\n");
    holder.until_it_shows(terminal, "hello ada");
    holder.until_it_shows(terminal, "prompt 1");
    assert_eq!(holder.reason_of(terminal), None);
}

#[test]
fn a_shell_that_is_not_there_is_not_started() {
    let mut holder = Holder::new(&Plan {
        shell: "/no/such/shell".into(),
        ..Plan::named("no-shell")
    });
    for wanted in [Wanted::DrawerShell, command(&["/bin/ls"])] {
        let terminal = holder.begin(wanted);
        assert_eq!(holder.until_it_failed(terminal), Reason::ShellNotStarted);
    }
}

#[test]
fn a_shell_that_ends_before_the_command_runs_is_not_started() {
    let mut holder = Holder::new(&Plan::named("shell-that-ends"));
    holder.write_in_the_home(".zshrc", "exit 0\n");
    let terminal = holder.begin(command(&["/bin/ls"]));
    assert_eq!(holder.until_it_failed(terminal), Reason::ShellNotStarted);
    assert_eq!(holder.programs.pseudo_terminals(), 0);
}

#[test]
fn a_start_that_waits_for_an_answer_is_given_up_after_its_time() {
    let mut holder = Holder::new(&Plan::named("question-of-a-command"));
    holder.write_in_the_home(".zshrc", &format!("print $$ > ../shell\n{QUESTION}"));
    let request = holder.request(command(&["/bin/ls"]), "~/");
    let terminal = request.terminal;
    holder.start(request);
    let shell = holder.number_in("shell");
    holder.until_it_shows(terminal, "What is your name?");
    holder.set_the_clock_ahead(LONGEST_START.checked_sub(Duration::from_secs(5)).unwrap());
    assert_eq!(holder.reason_of(terminal), None);
    holder.set_the_clock_ahead(Duration::from_secs(5));
    assert_eq!(holder.reason_of(terminal), Some(Reason::StartTimedOut));
    holder.until_nothing_is_open();
    assert!(!is_there(shell));
}

#[test]
fn a_start_of_which_nothing_is_heard_is_given_up_after_its_time() {
    let mut holder = Holder::new(&Plan {
        settings_of_the_helper: Some("exec sleep 60"),
        ..Plan::named("silent-helper")
    });
    for wanted in [Wanted::DrawerShell, command(&["/bin/ls"])] {
        let terminal = holder.begin(wanted);
        holder.set_the_clock_ahead(LONGEST_START);
        assert_eq!(holder.reason_of(terminal), Some(Reason::StartTimedOut));
    }
    holder.until_nothing_is_open();
}

#[test]
fn a_start_that_is_held_up_fails_after_ten_seconds_and_holds_no_other_terminal_up() {
    let mut holder = Holder::new(&Plan {
        settings_of_the_helper: Some("[ ! -e \"${0%/*}/hangs\" ] || exec sleep 60"),
        ..Plan::named("held-up")
    });
    let other = holder.run(command(&["/bin/cat"]));
    fs::write(holder.folder.join("hangs"), "").unwrap();
    let held_up = holder.begin(Wanted::DrawerShell);
    let last_seconds = Duration::from_secs(2);
    holder.set_the_clock_ahead(LONGEST_START.checked_sub(last_seconds).unwrap());
    holder.send(other, b"goes on\n");
    holder.until_it_shows(other, "goes on");
    assert_eq!(holder.reason_of(held_up), None);
    holder.set_the_clock_ahead(last_seconds);
    assert_eq!(holder.reason_of(held_up), Some(Reason::StartTimedOut));
}

#[test]
fn a_terminal_starts_again_before_the_failed_start_was_given_back() {
    let mut holder = Holder::new(&Plan::named("start-after-a-failed-one"));
    holder.write_in_the_home(".zshrc", "[[ -e ~/quick ]] || sleep 60\n");
    let request = holder.request(lines_of("echo it runs"), "/usr/share");
    let terminal = request.terminal;
    holder.start(request.clone());
    holder.set_the_clock_ahead(LONGEST_START);
    assert_eq!(holder.reason_of(terminal), Some(Reason::StartTimedOut));
    assert_eq!(holder.programs.pseudo_terminals(), 1);
    holder.write_in_the_home("quick", "");
    assert!(matches!(holder.start(request), Answer::Begun(_)));
    holder.until_it_shows(terminal, "it runs");
    assert_eq!(holder.until_it_ended(terminal), End::Status(0));
    holder.until_nothing_is_open();
}

#[test]
fn a_terminal_starts_when_its_folder_is_there_again() {
    let mut holder = Holder::new(&Plan::named("folder-again"));
    let request = holder.request(command(&["/bin/pwd"]), "~/work");
    let terminal = request.terminal;
    holder.start(request.clone());
    assert_eq!(holder.until_it_failed(terminal), Reason::FolderMissing);
    let work = holder.home.join("work");
    fs::create_dir(&work).unwrap();
    holder.start(request);
    assert_eq!(holder.until_it_ended(terminal), End::Status(0));
    assert_eq!(holder.text(terminal).trim(), work.to_str().unwrap());
}
