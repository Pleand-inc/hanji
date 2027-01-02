#![cfg(test)]

use std::env;
use std::thread;
use std::time::{Duration, Instant};

use hanji_system::{Change, End, Invocation, Program, PseudoTerminal, Size, Wakes, WayToEnd};
use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};

use crate::waiting::becomes_readable;

const PATIENCE: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_millis(5);
const A_PROGRAM_IN_A_GROUP_OF_ITS_OWN: &str =
    "exec /usr/bin/perl -e 'setpgrp; $| = 1; print \"ready\"; sleep 60'";
const SIZE: Size = Size {
    columns: 80,
    rows: 24,
    cell_width: 8,
    cell_height: 16,
};

fn start(terminal: &mut PseudoTerminal, line: &str) -> Program {
    let shell = Invocation {
        program: "/bin/sh".into(),
        arguments: vec!["-c".into(), line.into()],
        environment: env::vars_os().collect(),
        folder: Some("/usr".into()),
    };
    let (_, waker) = Wakes::pair().unwrap();
    terminal.start(&shell, &waker).unwrap().program
}

fn printed_until(terminal: &mut PseudoTerminal, last: &str) -> String {
    let begun = Instant::now();
    let mut printed = String::new();
    while !printed.contains(last) {
        assert!(begun.elapsed() < PATIENCE, "only {printed:?} came");
        assert!(becomes_readable(terminal));
        printed.push_str(&String::from_utf8(terminal.read().bytes).unwrap());
    }
    printed
}

fn end_of(program: &Program) -> End {
    let begun = Instant::now();
    loop {
        match program.change() {
            Some(Change::Ended(end)) => return end,
            Some(Change::Stopped(_)) | None => {
                assert!(begun.elapsed() < PATIENCE, "the program did not end");
                thread::sleep(PAUSE);
            }
        }
    }
}

#[test]
fn a_program_gets_its_folder_its_input_and_the_size_of_its_terminal() {
    let mut terminal = PseudoTerminal::open(SIZE).unwrap();
    terminal
        .resize(Size {
            columns: 100,
            ..SIZE
        })
        .unwrap();
    let program = start(
        &mut terminal,
        "read word; stty size; echo \"got $word in $(pwd)\"; exit 7",
    );
    assert_eq!(terminal.write(b"key\n").unwrap(), 4);
    let printed = printed_until(&mut terminal, "got key in /usr");
    assert!(printed.contains("24 100"), "{printed:?}");
    assert_eq!(end_of(&program), End::Status(7));
}

fn wait_for_the_end_without_taking_it(program: &Program) {
    let process = Pid::from_raw(program.number()).unwrap();
    let ended_and_still_listed = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT;
    waitid(WaitId::Pid(process), ended_and_still_listed).unwrap();
}

#[test]
fn a_group_has_ended_when_the_system_lists_no_process_of_it_and_not_before() {
    let mut terminal = PseudoTerminal::open(SIZE).unwrap();
    let program = start(&mut terminal, A_PROGRAM_IN_A_GROUP_OF_ITS_OWN);
    printed_until(&mut terminal, "ready");
    assert!(!program.group().has_ended());
    program.kill();
    wait_for_the_end_without_taking_it(&program);
    assert!(!program.group().has_ended());
    assert_eq!(end_of(&program), End::Signal(9));
    assert!(program.group().has_ended());
}

#[test]
fn a_program_ends_by_the_way_that_is_asked() {
    for (way, signal) in [(WayToEnd::HangUp, 1), (WayToEnd::Kill, 9)] {
        let mut terminal = PseudoTerminal::open(SIZE).unwrap();
        let program = start(&mut terminal, "exec sleep 60");
        assert!(program.is_there());
        program.end_with(None, way);
        assert_eq!(end_of(&program), End::Signal(signal));
        assert!(!program.is_there());
    }
}
