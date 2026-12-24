#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_holder::programs::{InputRefusal, MOST_WAITING_INPUT, StartRequest, TerminalNumber};
use rustix::process::Signal;

use crate::holder::{Holder, PROBE, Plan, command, lines_of, send_signal};

const MESSAGES: usize = 1_000;
const QUESTIONS: usize = 200;
const REPLY: &[u8] = b"\x1b[1;1R";

fn ready(holder: &mut Holder, words: &[&str]) -> TerminalNumber {
    let terminal = holder.begin(command(words));
    holder.until_it_shows(terminal, "ready");
    terminal
}

fn read_by_the_program(holder: &mut Holder, terminal: TerminalNumber) -> Vec<u8> {
    holder.until_it_ended(terminal);
    fs::read(holder.folder.join("read")).unwrap()
}

fn file_to_read_into(holder: &Holder) -> String {
    holder.folder.join("read").display().to_string()
}

fn group(first: u8, message: usize) -> Vec<u8> {
    let letter = u8::try_from(message % 26).unwrap();
    vec![first + letter; 10]
}

#[test]
fn a_backspace_takes_back_one_korean_syllable() {
    let mut holder = Holder::new(&Plan::named("korean-line"));
    let file = file_to_read_into(&holder);
    let terminal = holder.begin(lines_of(&format!("echo ready; cat > '{file}'")));
    holder.until_it_shows(terminal, "ready");
    holder.send(terminal, "가나\x7f\n\x04".as_bytes());
    assert_eq!(
        read_by_the_program(&mut holder, terminal),
        "가\n".as_bytes()
    );
}

#[test]
fn the_reply_of_the_engine_comes_between_what_was_typed_before_and_after() {
    let mut holder = Holder::new(&Plan::named("turns"));
    let file = file_to_read_into(&holder);
    let terminal = ready(&mut holder, &[PROBE, "turns", &file]);
    holder.send(terminal, b"a");
    holder.until("the question for the cursor", |holder| {
        holder.answered_questions(terminal) == 1
    });
    holder.send(terminal, b"b");
    let read = read_by_the_program(&mut holder, terminal);
    assert_eq!(read, [b"a", REPLY, b"b"].concat());
}

#[test]
fn a_program_that_reads_line_by_line_gets_every_line() {
    let mut holder = Holder::new(&Plan::named("lines"));
    let terminal = holder.begin(lines_of("stty -echo -opost; echo ready; exec cat"));
    holder.until_it_shows(terminal, "ready\n");
    let lines: Vec<_> = (0..3_000)
        .map(|number| format!("{number:04} {}\n", "x".repeat(94)))
        .collect();
    holder.send(terminal, lines.concat().as_bytes());
    holder.until_it_shows(terminal, &lines[2_999]);
    assert_eq!(holder.text(terminal), format!("ready\n{}", lines.concat()));
}

#[test]
fn a_long_text_reaches_a_slow_program_whole() {
    let mut holder = Holder::new(&Plan::named("paste"));
    let file = file_to_read_into(&holder);
    let terminal = ready(&mut holder, &[PROBE, "slowly", "300000", &file]);
    let text: Vec<_> = (b'a'..=b'z').cycle().take(300_000).collect();
    holder.send(terminal, &text);
    assert_eq!(read_by_the_program(&mut holder, terminal), text);
}

#[test]
fn the_messages_of_two_viewers_stay_whole_and_in_order() {
    let mut holder = Holder::new(&Plan::named("two-viewers"));
    let file = file_to_read_into(&holder);
    let terminal = ready(&mut holder, &[PROBE, "slowly", "20000", &file]);
    let mut sent = Vec::new();
    for message in 0..MESSAGES {
        for first in *b"aA" {
            let bytes = group(first, message);
            holder.send(terminal, &bytes);
            sent.extend(bytes);
        }
    }
    assert_eq!(read_by_the_program(&mut holder, terminal), sent);
}

fn without_the_replies(read: &[u8]) -> Vec<u8> {
    let mut rest = read;
    let mut groups = Vec::new();
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(REPLY) {
            rest = after;
        } else {
            let (group, after) = rest.split_at(10);
            groups.extend(group);
            rest = after;
        }
    }
    groups
}

#[test]
fn replies_and_messages_stay_whole_beside_each_other() {
    let mut holder = Holder::new(&Plan::named("replies"));
    let file = file_to_read_into(&holder);
    let questions = QUESTIONS.to_string();
    let terminal = ready(&mut holder, &[PROBE, "ask", &questions, "10000", &file]);
    let mut sent = Vec::new();
    for message in 0..MESSAGES {
        let bytes = group(b'a', message);
        holder.send(terminal, &bytes);
        sent.extend(bytes);
        holder.step();
    }
    let read = read_by_the_program(&mut holder, terminal);
    assert_eq!(read.len(), 10_000 + QUESTIONS * REPLY.len());
    assert_eq!(without_the_replies(&read), sent);
}

#[test]
fn input_above_its_bound_is_refused_whole_and_another_terminal_takes_its_own() {
    let mut holder = Holder::new(&Plan::named("bound"));
    let deaf = holder.begin(lines_of("stty raw -echo; echo ready; sleep 60"));
    holder.until_it_shows(deaf, "ready");
    let file = file_to_read_into(&holder);
    let other = ready(&mut holder, &[PROBE, "slowly", "10", &file]);
    holder.send(deaf, &vec![b'x'; MOST_WAITING_INPUT]);
    let room = MOST_WAITING_INPUT - holder.programs.waiting_input(deaf);
    holder.send(deaf, &vec![b'x'; room]);
    assert_eq!(holder.programs.waiting_input(deaf), MOST_WAITING_INPUT);
    assert_eq!(
        holder.programs.input(deaf, b"0123456789"),
        Err(InputRefusal::Full)
    );
    assert_eq!(holder.programs.reply(deaf, REPLY), Err(InputRefusal::Full));
    assert_eq!(holder.programs.waiting_input(deaf), MOST_WAITING_INPUT);
    holder.send(other, b"0123456789");
    assert_eq!(read_by_the_program(&mut holder, other), b"0123456789");
}

#[test]
fn input_that_waited_for_a_program_that_ended_reaches_no_later_one() {
    let mut holder = Holder::new(&Plan::named("input-of-an-ended-one"));
    let deaf = holder.request(
        lines_of("stty raw -echo; echo ready; exec sleep 60"),
        "/usr/share",
    );
    let terminal = deaf.terminal;
    holder.start(deaf.clone());
    holder.until_it_shows(terminal, "ready");
    holder.send(terminal, &vec![b'a'; 1_048_576]);
    holder.go_on_for(Duration::from_millis(300));
    assert!(holder.programs.waiting_input(terminal) > 0);
    send_signal(holder.programs.process_of(terminal).unwrap(), Signal::KILL);
    holder.until_it_ended(terminal);
    let read = holder.folder.join("read");
    let reader = lines_of(&format!(
        "stty raw -echo; echo reads; exec cat > '{}'",
        read.display()
    ));
    holder.start(StartRequest {
        wanted: reader,
        ..deaf
    });
    holder.until_it_shows(terminal, "reads");
    holder.send(terminal, b"b");
    holder.until("a byte that was read", |_| {
        fs::read(&read).is_ok_and(|bytes| !bytes.is_empty())
    });
    holder.go_on_for(Duration::from_millis(300));
    assert_eq!(fs::read(&read).unwrap(), b"b");
}

#[test]
fn input_for_a_terminal_without_a_running_program_is_refused() {
    let mut holder = Holder::new(&Plan::named("not-running"));
    let file = file_to_read_into(&holder);
    let terminal = holder.begin(command(&[PROBE, "slowly", "3", &file]));
    assert_eq!(
        holder.programs.input(terminal, b"early"),
        Err(InputRefusal::NotRunning)
    );
    holder.until_it_shows(terminal, "ready");
    holder.send(terminal, b"abc");
    assert_eq!(read_by_the_program(&mut holder, terminal), b"abc");
    assert_eq!(
        holder.programs.input(terminal, b"late"),
        Err(InputRefusal::NotRunning)
    );
}
