#![cfg(test)]

use std::fs;
use std::time::{Duration, Instant};

use hanji_holder::programs::{End, EndedProcess, TerminalNumber, Wanted};
use rustix::process::Signal;

use crate::holder::{
    BASH, Holder, NUMBERED_PROMPTS, PROBE, Plan, is_stopped, is_there, lines_of, send_signal,
    told_by_ps,
};

const TO_THE_KILL: Duration = Duration::from_secs(5);
const ALMOST_TO_THE_KILL: Duration = Duration::from_secs(4);
const LONGEST_END_AT_THE_HANG_UP: Duration = Duration::from_secs(1);
const LONGEST_END_BY_THE_KILL: Duration = Duration::from_secs(6);

fn number_of_itself(holder: &Holder, file: &str) -> String {
    format!("echo $$ > '{}'", holder.folder.join(file).display())
}

fn at_its_first_prompt(holder: &mut Holder) -> TerminalNumber {
    let terminal = holder.run(Wanted::DrawerShell);
    holder.until_it_shows(terminal, "prompt 1");
    terminal
}

pub fn shell_with(holder: &mut Holder, foreground: &str) -> (TerminalNumber, i32) {
    let terminal = at_its_first_prompt(holder);
    let number = number_of_itself(holder, "front");
    holder.send(
        terminal,
        format!("sh -c \"{}; {foreground}\"\n", number.replace('$', "\\$")).as_bytes(),
    );
    let program = holder.number_in("front");
    (terminal, program)
}

fn stays(holder: &mut Holder, process: i32) {
    holder.go_on_for(Duration::from_millis(300));
    assert!(is_there(process));
}

#[test]
fn a_shell_and_its_program_end_at_the_hang_up() {
    let mut holder = Holder::new(&Plan::named("hang-up"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let (terminal, program) = shell_with(&mut holder, "exec sleep 1000");
    let shell = holder.programs.process_of(terminal).unwrap();
    let closed = Instant::now();
    holder.close(terminal);
    holder.until_nothing_is_open();
    holder.until_it_is_gone(program);
    assert!(closed.elapsed() < LONGEST_END_AT_THE_HANG_UP);
    assert!(!is_there(shell));
    holder.set_the_clock_ahead(TO_THE_KILL);
    assert!(holder.programs.is_settled());
}

#[test]
fn a_closed_terminal_is_gone_while_its_program_runs() {
    let mut holder = Holder::new(&Plan::named("gone-at-once"));
    let terminal = holder.begin(lines_of("trap '' HUP; echo ready; sleep 60"));
    holder.until_it_shows(terminal, "ready");
    let program = holder.programs.process_of(terminal).unwrap();
    holder.close(terminal);
    assert_eq!(holder.programs.process_of(terminal), None);
    assert!(!holder.programs.close(terminal, holder.now()));
    assert!(is_there(program));
    assert!(!holder.programs.is_settled());
}

#[test]
fn a_program_that_ignores_the_hang_up_is_killed_after_its_time() {
    let mut holder = Holder::new(&Plan::named("ignoring"));
    let terminal = holder.begin(lines_of("trap '' HUP; echo ready; sleep 60"));
    holder.until_it_shows(terminal, "ready");
    let program = holder.programs.process_of(terminal).unwrap();
    holder.close(terminal);
    holder.set_the_clock_ahead(ALMOST_TO_THE_KILL);
    stays(&mut holder, program);
    holder.set_the_clock_ahead(TO_THE_KILL);
    holder.until_nothing_is_open();
    assert!(!is_there(program));
}

#[test]
fn a_program_in_front_that_ignores_the_hang_up_is_killed_after_its_shell_ended() {
    let mut holder = Holder::new(&Plan::named("ignoring-in-front"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let (terminal, program) = shell_with(&mut holder, "trap '' HUP; sleep 60; sleep 1");
    holder.until("the hang-up to be ignored", |holder| {
        holder.programs.works_in_the_foreground(terminal)
    });
    holder.go_on_for(Duration::from_millis(200));
    let shell = holder.programs.process_of(terminal).unwrap();
    let closed = holder.now();
    holder.close(terminal);
    holder.until_nothing_is_open();
    assert!(!is_there(shell));
    assert!(holder.now() - closed < LONGEST_END_AT_THE_HANG_UP);
    stays(&mut holder, program);
    assert!(!holder.programs.is_settled());
    holder.set_the_clock_ahead(TO_THE_KILL);
    holder.until_it_is_gone(program);
    assert!(holder.now() - closed < LONGEST_END_BY_THE_KILL);
    assert!(holder.programs.is_settled());
}

#[test]
fn a_shell_and_its_program_that_both_ignore_the_hang_up_are_killed_after_their_time() {
    let mut holder = Holder::new(&Plan {
        shell: BASH.into(),
        ..Plan::named("both-ignoring")
    });
    holder.write_in_the_home(".bash_profile", "trap '' HUP\necho prompt 1\n");
    let (terminal, program) = shell_with(&mut holder, "sleep 60; sleep 1");
    let shell = holder.programs.process_of(terminal).unwrap();
    holder.close(terminal);
    holder.set_the_clock_ahead(ALMOST_TO_THE_KILL);
    stays(&mut holder, program);
    assert!(is_there(shell));
    holder.set_the_clock_ahead(TO_THE_KILL);
    holder.until_nothing_is_open();
    holder.until_it_is_gone(program);
    assert!(!is_there(shell));
}

#[test]
fn a_shell_that_was_stopped_from_outside_acts_on_the_hang_up() {
    let mut holder = Holder::new(&Plan::named("stopped-shell"));
    holder.write_in_the_home(
        ".zshrc",
        &format!("{NUMBERED_PROMPTS}zshexit() {{ print hung up >> ~/told }}\n"),
    );
    let terminal = at_its_first_prompt(&mut holder);
    let shell = holder.programs.process_of(terminal).unwrap();
    send_signal(shell, Signal::STOP);
    holder.go_on_for(Duration::from_millis(300));
    assert!(is_stopped(shell));
    let closed = Instant::now();
    holder.close(terminal);
    holder.until_nothing_is_open();
    assert!(!is_there(shell));
    assert!(closed.elapsed() < LONGEST_END_AT_THE_HANG_UP);
    assert_eq!(
        fs::read_to_string(holder.home.join("told")).unwrap(),
        "hung up\n"
    );
}

#[test]
fn a_program_that_a_key_stopped_ends_with_its_shell() {
    let mut holder = Holder::new(&Plan::named("stopped-program"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let (terminal, program) = shell_with(&mut holder, "exec sleep 60");
    holder.until("a program that is `sleep`", |_| {
        told_by_ps(program, "comm") == "sleep"
    });
    holder.send(terminal, b"\x1a");
    holder.until_it_shows(terminal, "prompt 2");
    assert!(is_stopped(program));
    let shell = holder.programs.process_of(terminal).unwrap();
    holder.close(terminal);
    holder.set_the_clock_ahead(TO_THE_KILL);
    holder.until_nothing_is_open();
    holder.until_it_is_gone(program);
    assert!(!is_there(shell));
}

#[test]
fn a_program_prints_all_that_it_has_left_before_it_ends() {
    let mut holder = Holder::new(&Plan::named("much-left"));
    let told = holder.folder.join("told");
    let terminal = holder.begin(lines_of(&format!(
        "trap \"head -c 1000000 /dev/zero | tr '\\\\0' x; echo printed > '{}'; exit 7\" HUP
        echo ready; while :; do sleep 0.05; done",
        told.display()
    )));
    holder.until_it_shows(terminal, "ready");
    let process = holder.programs.process_of(terminal).unwrap();
    holder.close(terminal);
    holder.until_nothing_is_open();
    assert_eq!(fs::read_to_string(told).unwrap(), "printed\n");
    let end = End::Status(7);
    assert_eq!(
        holder.programs.take_the_ended_processes(),
        [EndedProcess { process, end }]
    );
}

#[test]
fn a_terminal_that_is_closed_while_it_starts_runs_no_program() {
    let mut holder = Holder::new(&Plan::named("closed-at-its-start"));
    let marker = holder.folder.join("marker");
    let touch = format!("touch '{}'", marker.display());
    holder.write_in_the_home(".zshrc", "sleep 60\n");
    let at_once = holder.begin(lines_of(&touch));
    holder.close(at_once);
    let within = holder.begin(lines_of(&touch));
    holder.go_on_for(Duration::from_millis(200));
    holder.close(within);
    holder.set_the_clock_ahead(TO_THE_KILL);
    holder.until_nothing_is_open();
    assert_eq!(holder.happened, []);
    assert!(!marker.exists());
}

#[test]
fn a_program_that_left_its_terminal_runs_on() {
    let mut holder = Holder::new(&Plan::named("detached"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let terminal = at_its_first_prompt(&mut holder);
    let folder = holder.folder.display().to_string();
    holder.send(
        terminal,
        format!(
            "nohup sleep 60 > /dev/null 2>&1 & print $! > '{folder}/behind'; \
             '{PROBE}' detach '{folder}/apart'\n"
        )
        .as_bytes(),
    );
    let behind = holder.number_in("behind");
    let apart = holder.number_in("apart");
    let shell = holder.programs.process_of(terminal).unwrap();
    holder.close(terminal);
    holder.set_the_clock_ahead(TO_THE_KILL);
    holder.until_nothing_is_open();
    assert!(!is_there(shell));
    for process in [behind, apart] {
        stays(&mut holder, process);
        send_signal(process, Signal::KILL);
    }
}
