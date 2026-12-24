#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_holder::programs::{End, Happened};
use rustix::process::Signal;

use crate::holder::{Holder, Plan, command, lines_of, send_signal};

const LONG_ENOUGH_FOR_100_MB: Duration = Duration::from_mins(10);

#[test]
fn the_output_of_a_short_program_is_whole_each_time() {
    let mut holder = Holder::new(&Plan::named("short-programs"));
    let terminals: Vec<_> = (0..100)
        .map(|_| holder.run(command(&["/bin/echo", "hello"])))
        .collect();
    for terminal in terminals {
        assert_eq!(holder.until_it_ended(terminal), End::Status(0));
        assert_eq!(holder.text(terminal), "hello\r\n");
    }
    assert_eq!(holder.programs.pseudo_terminals(), 0);
}

#[test]
fn a_program_ends_with_its_status() {
    let mut holder = Holder::new(&Plan::named("status"));
    let terminal = holder.begin(lines_of("exit 3"));
    assert_eq!(holder.until_it_ended(terminal), End::Status(3));
}

#[test]
fn a_program_that_a_signal_ended_is_told_with_the_signal() {
    let mut holder = Holder::new(&Plan::named("killed"));
    let terminal = holder.run(command(&["sleep", "60"]));
    send_signal(holder.programs.process_of(terminal).unwrap(), Signal::KILL);
    assert_eq!(holder.until_it_ended(terminal), End::Signal(9));
}

#[test]
fn nothing_is_told_after_the_end() {
    let mut holder = Holder::new(&Plan::named("last-output"));
    let terminal = holder.begin(lines_of("echo the last words"));
    holder.until_it_ended(terminal);
    assert!(holder.text(terminal).contains("the last words"));
    holder.go_on_for(Duration::from_millis(300));
    assert!(matches!(
        holder.happened.last(),
        Some(Happened::Ended { .. })
    ));
}

#[test]
fn a_program_in_the_background_does_not_hold_the_end_back() {
    let mut holder = Holder::new(&Plan::named("background"));
    let noise = "(trap '' HUP; for _ in $(seq 2000); do echo noise; sleep 0.01; done) &";
    let terminal = holder.begin(lines_of(&format!(
        "{noise}\nsleep 0.5; echo the shell ends; exit 4"
    )));
    holder.until_it_shows(terminal, "the shell ends");
    let about_to_end = Instant::now();
    assert_eq!(holder.until_it_ended(terminal), End::Status(4));
    assert!(holder.text(terminal).contains("noise"));
    assert!(about_to_end.elapsed() < Duration::from_secs(1));
    assert_eq!(holder.programs.pseudo_terminals(), 0);
    let text = holder.text(terminal);
    holder.go_on_for(Duration::from_millis(300));
    assert_eq!(holder.text(terminal), text);
}

#[test]
fn what_a_program_in_the_background_prints_is_read_for_200_milliseconds_at_most() {
    let mut holder = Holder::new(&Plan::named("bound-of-the-background"));
    let terminal = holder.begin(lines_of(
        "(trap '' HUP; for _ in $(seq 2000); do echo noise; sleep 0.01; done) &
         sleep 0.5; exit 4",
    ));
    holder.until_it_shows(terminal, "noise");
    let shell = holder.programs.process_of(terminal).unwrap();
    holder.until_it_is_gone(shell);
    holder.set_the_clock_ahead(Duration::from_millis(200));
    assert_eq!(holder.end_of(terminal), Some(End::Status(4)));
}

#[test]
fn much_output_is_read_while_nobody_looks() {
    let mut holder = Holder::new(&Plan::named("much-output"));
    holder.patience = LONG_ENOUGH_FOR_100_MB;
    let terminal = holder.begin(lines_of(
        "head -c 100000000 /dev/zero | tr '\\0' x; echo; echo the last line",
    ));
    assert_eq!(holder.until_it_ended(terminal), End::Status(0));
    assert!(holder.text(terminal).ends_with("the last line\r\n"));
}
