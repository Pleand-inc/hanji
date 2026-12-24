#![cfg(test)]

use std::time::Duration;

use hanji_holder::programs::{Answer, End, Wanted};
use rustix::process::Signal;

use crate::closing::shell_with;
use crate::holder::{
    Holder, NUMBERED_PROMPTS, Plan, command, is_stopped, is_there, send_signal, told_by_ps,
};

const INTERRUPT: &[u8] = b"\x03";
const STOP: &[u8] = b"\x1a";
const SLEEP: &str = "/bin/sleep";
const SLEEPS: &str = "exec '/bin/sleep', '60';";
const WAITS_FOR_ITS_CHILD: &str = "
    $child = fork;
    if ($child == 0) {
        exec '/bin/sleep', '60';
    }
    open($file, '>', $ARGV[0]);
    print $file $child;
    close $file;
    waitpid($child, 0);
";
const HAS_A_MEMBER_WHOSE_PARENT_LEADS_ANOTHER_GROUP: &str = "
    $program = $$;
    pipe($joined, $joins);
    if (fork == 0) {
        setpgrp(0, 0);
        $member = fork;
        if ($member == 0) {
            setpgrp(0, $program);
            print $joins 'joined';
            close $joins;
            exec '/bin/sleep', '60';
        }
        close $joins;
        waitpid($member, 0);
        exit;
    }
    close $joins;
    <$joined>;
";

fn that_the_system_stops(then: &str, arguments: &[&str]) -> Wanted {
    let program = [HAS_A_MEMBER_WHOSE_PARENT_LEADS_ANOTHER_GROUP, then].concat();
    command(&[&["/usr/bin/perl", "-e", &program], arguments].concat())
}

#[test]
fn an_interrupt_ends_a_command() {
    let mut holder = Holder::new(&Plan::named("interrupt"));
    let terminal = holder.run(command(&["sleep", "60"]));
    holder.until_the_program_is(terminal, SLEEP);
    holder.send(terminal, INTERRUPT);
    assert_eq!(holder.until_it_ended(terminal), End::Signal(2));
}

#[test]
fn a_stop_and_an_interrupt_reach_the_program_of_a_shell() {
    let mut holder = Holder::new(&Plan::named("keys-of-a-shell"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let terminal = holder.run(Wanted::DrawerShell);
    holder.until_it_shows(terminal, "prompt 1");
    holder.send(terminal, b"sleep 60\n");
    holder.until("the program in front", |holder| {
        holder.programs.works_in_the_foreground(terminal)
    });
    holder.send(terminal, STOP);
    holder.until_it_shows(terminal, "prompt 2");
    assert!(holder.text(terminal).contains("suspended"));
    holder.send(terminal, b"fg\n");
    holder.until("the program in front again", |holder| {
        holder.programs.works_in_the_foreground(terminal)
    });
    holder.send(terminal, INTERRUPT);
    holder.until_it_shows(terminal, "prompt 3");
    holder.send(terminal, b"print jobs left: ${#jobstates}\n");
    holder.until_it_shows(terminal, "jobs left: 0");
}

#[test]
fn a_command_by_itself_is_not_stopped_by_the_key_that_stops() {
    let mut holder = Holder::new(&Plan::named("stopped-command"));
    let terminal = holder.run(command(&["sleep", "60"]));
    holder.until_the_program_is(terminal, SLEEP);
    holder.send(terminal, STOP);
    holder.until_it_shows(terminal, "^Z");
    holder.go_on_for(Duration::from_secs(1));
    assert!(!is_stopped(holder.programs.process_of(terminal).unwrap()));
    assert_eq!(holder.end_of(terminal), None);
}

#[test]
fn a_command_and_its_child_that_a_key_stopped_both_go_on() {
    let mut holder = Holder::new(&Plan::named("stopped-with-a-child"));
    let number = holder.folder.join("child");
    let terminal = holder.run(that_the_system_stops(
        WAITS_FOR_ITS_CHILD,
        &[number.to_str().unwrap()],
    ));
    let child = holder.number_in("child");
    let program = holder.programs.process_of(terminal).unwrap();
    holder.until("the child in the group of its command", |_| {
        told_by_ps(child, "comm") == SLEEP && told_by_ps(child, "pgid") == program.to_string()
    });
    holder.send(terminal, STOP);
    holder.go_on_for(Duration::from_secs(1));
    assert!(!is_stopped(program));
    assert!(!is_stopped(child));
    assert_eq!(holder.end_of(terminal), None);
}

#[test]
fn a_program_of_a_shell_that_a_key_stopped_is_left_to_the_shell() {
    let mut holder = Holder::new(&Plan::named("stopped-below-a-shell"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let (terminal, sleep) = shell_with(&mut holder, "exec sleep 100");
    holder.until("the program in front", |holder| {
        holder.programs.works_in_the_foreground(terminal) && told_by_ps(sleep, "comm") == "sleep"
    });
    holder.send(terminal, STOP);
    holder.go_on_for(Duration::from_secs(1));
    assert!(is_stopped(sleep));
}

#[test]
fn a_command_by_itself_is_not_stopped_by_the_signals_of_the_background() {
    let mut holder = Holder::new(&Plan::named("by-itself"));
    for signal in [Signal::TTIN, Signal::TTOU] {
        let terminal = holder.run(command(&["sleep", "60"]));
        holder.until_the_program_is(terminal, SLEEP);
        let process = holder.programs.process_of(terminal).unwrap();
        send_signal(process, signal);
        holder.go_on_for(Duration::from_millis(300));
        assert!(!is_stopped(process), "{signal:?}");
        assert_eq!(holder.end_of(terminal), None);
    }
}

#[test]
fn a_command_that_was_stopped_for_being_in_the_background_stays_stopped() {
    let mut holder = Holder::new(&Plan::named("stopped-in-the-background"));
    for signal in [Signal::TTIN, Signal::TTOU] {
        let terminal = holder.run(that_the_system_stops(SLEEPS, &[]));
        holder.until_the_program_is(terminal, SLEEP);
        let process = holder.programs.process_of(terminal).unwrap();
        send_signal(process, signal);
        holder.go_on_for(Duration::from_millis(300));
        assert!(is_stopped(process), "{signal:?}");
    }
}

#[test]
fn a_command_that_was_stopped_in_the_background_runs_on_until_its_tab_is_closed() {
    let mut holder = Holder::new(&Plan::named("stopped-until-it-is-closed"));
    let request = holder.request(that_the_system_stops(SLEEPS, &[]), "/usr/share");
    let terminal = request.terminal;
    holder.start(request.clone());
    holder.until_it_runs(terminal);
    holder.until_the_program_is(terminal, SLEEP);
    let process = holder.programs.process_of(terminal).unwrap();
    send_signal(process, Signal::TTIN);
    holder.go_on_for(Duration::from_millis(300));
    assert_eq!(holder.start(request), Answer::AlreadyRunning);
    holder.go_on_for(Duration::from_millis(300));
    assert!(is_stopped(process));
    holder.close(terminal);
    holder.until_it_is_gone(process);
}

#[test]
fn an_interrupt_waits_behind_the_input_that_a_command_does_not_read() {
    let mut holder = Holder::new(&Plan::named("interrupt-behind-input"));
    let terminal = holder.run(command(&["sleep", "1000"]));
    holder.until_the_program_is(terminal, SLEEP);
    let process = holder.programs.process_of(terminal).unwrap();
    let line = [[b'a'; 79].as_slice(), b"\n"].concat();
    holder.send(terminal, &line.repeat(1_048_576 / line.len()));
    holder.go_on_for(Duration::from_millis(300));
    assert!(holder.programs.waiting_input(terminal) > 0);
    holder.send(terminal, INTERRUPT);
    holder.go_on_for(Duration::from_secs(1));
    assert!(is_there(process));
    assert_eq!(holder.end_of(terminal), None);
    holder.close(terminal);
    holder.until_it_is_gone(process);
}

#[test]
fn a_program_works_in_a_drawer_only_while_it_is_in_front() {
    let mut holder = Holder::new(&Plan::named("in-front"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let terminal = holder.run(Wanted::DrawerShell);
    holder.until_it_shows(terminal, "prompt 1");
    assert!(!holder.programs.works_in_the_foreground(terminal));
    holder.send(terminal, b"sleep 60 &\n");
    holder.until_it_shows(terminal, "prompt 2");
    assert!(!holder.programs.works_in_the_foreground(terminal));
    holder.send(terminal, b"sleep 60\n");
    holder.until("the program in front", |holder| {
        holder.programs.works_in_the_foreground(terminal)
    });
}
