#![cfg(test)]

use std::process;
use std::time::Duration;

use hanji_holder::programs::{End, Failure, OpenFiles, Reason, Wanted};
use rustix::process::Signal;

use crate::descriptors::has_its_terminal_three_times_and_nothing_else;
use crate::holder::{BASH, Holder, PROBE, Plan, command, lines_of, send_signal, told_by_ps};

const OTHER_TERMINALS: usize = 20;

#[test]
fn a_program_has_its_terminal_three_times_and_nothing_else_of_the_holder() {
    let mut holder = Holder::new(&Plan {
        shell: BASH.into(),
        ..Plan::named("descriptors")
    });
    for _ in 0..OTHER_TERMINALS {
        holder.run(command(&["/bin/cat"]));
    }
    let terminal = holder.run(command(&["/bin/cat"]));
    holder.until_the_program_is(terminal, "/bin/cat");
    let program = holder.programs.process_of(terminal).unwrap();
    has_its_terminal_three_times_and_nothing_else(program);
    assert_eq!(told_by_ps(program, "blocked"), "0");
}

#[test]
fn no_signal_that_was_ignored_before_is_ignored_by_a_program() {
    let mut holder = Holder::new(&Plan {
        shell: BASH.into(),
        settings_of_the_helper: Some("trap '' HUP INT QUIT PIPE ALRM TERM USR1 USR2"),
        ..Plan::named("ignored-signals")
    });
    for signal in [
        Signal::HUP,
        Signal::INT,
        Signal::QUIT,
        Signal::PIPE,
        Signal::ALARM,
        Signal::TERM,
        Signal::USR1,
        Signal::USR2,
    ] {
        let terminal = holder.run(command(&["/bin/sleep", "60"]));
        holder.until_the_program_is(terminal, "/bin/sleep");
        send_signal(holder.programs.process_of(terminal).unwrap(), signal);
        assert_eq!(
            holder.until_it_ended(terminal),
            End::Signal(signal.as_raw())
        );
    }
}

#[test]
fn a_program_has_the_limit_of_open_files_that_the_holder_was_given() {
    let mut holder = Holder::new(&Plan {
        open_files: OpenFiles {
            soft: Some(200),
            ..OpenFiles::of_this_process()
        },
        ..Plan::named("open-files")
    });
    let terminal = holder.begin(lines_of("ulimit -n"));
    holder.until_it_ended(terminal);
    assert_eq!(holder.text(terminal).trim(), "200");
}

fn told_under(limit: &str, mode: &str) -> String {
    let told = process::Command::new("/bin/sh")
        .args(["-c", &format!("{limit}; exec '{PROBE}' {mode}")])
        .output()
        .unwrap();
    String::from_utf8(told.stdout).unwrap().trim().to_owned()
}

#[test]
fn the_limit_of_open_files_is_raised_as_far_as_the_system_lets_it() {
    assert_eq!(
        told_under("ulimit -S -n 256", "raise"),
        "from Some(256) to Some(1024)"
    );
    assert_eq!(
        told_under("ulimit -n 64", "raise"),
        "from Some(64) to Some(64)"
    );
}

#[test]
fn a_limit_that_is_higher_already_is_not_lowered() {
    let given = OpenFiles {
        soft: Some(4_096),
        hard: None,
    };
    assert_eq!(given.raised_to(1_024), given);
}

#[test]
fn a_start_without_a_descriptor_left_has_no_terminal() {
    assert_eq!(
        told_under("ulimit -n 40", "without-descriptors"),
        ["no-terminal"; 5].join(" ")
    );
}

#[test]
fn a_terminal_above_the_most_is_refused_until_a_closed_one_has_ended() {
    let mut holder = Holder::new(&Plan {
        shell: BASH.into(),
        most_terminals: 2,
        ..Plan::named("most-terminals")
    });
    let ignoring = holder.begin(lines_of("trap '' HUP; echo ready; sleep 60"));
    let running = holder.run(command(&["/bin/cat"]));
    holder.until_it_shows(ignoring, "ready");
    holder.close(ignoring);
    let request = holder.request(Wanted::DrawerShell, "/usr/share");
    let refused = holder
        .programs
        .start(request.clone(), holder.now())
        .unwrap_err();
    assert!(matches!(refused, Failure::TooManyTerminals));
    assert_eq!(refused.reason(), Reason::NoTerminal);
    holder.set_the_clock_ahead(Duration::from_secs(5));
    holder.until("the closed one given back", |holder| {
        holder.programs.pseudo_terminals() == 1
    });
    let terminal = request.terminal;
    holder.start(request);
    holder.until_it_runs(terminal);
    assert!(holder.programs.process_of(running).is_some());
}
