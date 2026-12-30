#![cfg(test)]

use std::env;
use std::iter::Peekable;
use std::str::Chars;
use std::thread;
use std::time::{Duration, Instant};

use hanji_system::{Change, End, Invocation, Program, PseudoTerminal, Size, Wakes};

use crate::waiting::{becomes_readable, is_writable_within};

const PATIENCE: Duration = Duration::from_secs(30);
const PAUSE: Duration = Duration::from_millis(20);
const ESCAPE: char = '\x1B';
const BELL: char = '\x07';

pub const SIZE: Size = Size {
    columns: 97,
    rows: 23,
    cell_width: 8,
    cell_height: 16,
};

pub struct Console {
    pub terminal: PseudoTerminal,
    pub program: Program,
    woken_at_the_end: Wakes,
    printed: Vec<u8>,
}

pub fn wait_until(holds: impl Fn() -> bool) {
    let begun = Instant::now();
    while !holds() {
        assert!(begun.elapsed() < PATIENCE, "it did not come to hold");
        thread::sleep(PAUSE);
    }
}

pub fn invocation(program: &str, arguments: &[&str]) -> Invocation {
    Invocation {
        program: program.into(),
        arguments: arguments.iter().map(Into::into).collect(),
        environment: env::vars_os().collect(),
        folder: None,
    }
}

fn pass_a_sequence(rest: &mut Peekable<Chars<'_>>) {
    match rest.next() {
        Some('[') => {
            rest.find(|character| ('\x40'..='\x7E').contains(character));
        }
        Some(']') => {
            while let Some(character) = rest.next() {
                if character == BELL || (character == ESCAPE && rest.next_if_eq(&'\\').is_some()) {
                    return;
                }
            }
        }
        Some(_) | None => {}
    }
}

fn without_sequences(text: &str) -> String {
    let mut rest = text.chars().peekable();
    let mut plain = String::new();
    while let Some(character) = rest.next() {
        if character == ESCAPE {
            pass_a_sequence(&mut rest);
        } else {
            plain.push(character);
        }
    }
    plain
}

impl Console {
    pub fn start(start: &Invocation) -> Self {
        let (woken_at_the_end, waker) = Wakes::when_a_child_changes().unwrap();
        let mut terminal = PseudoTerminal::open(SIZE).unwrap();
        let program = terminal.start(start, &waker).unwrap().program;
        Self {
            terminal,
            program,
            woken_at_the_end,
            printed: Vec::new(),
        }
    }

    pub fn text(&self) -> String {
        without_sequences(&String::from_utf8_lossy(&self.printed))
    }

    fn read(&mut self) -> bool {
        assert!(becomes_readable(&self.terminal), "only {:?}", self.text());
        let read = self.terminal.read();
        self.printed.extend(read.bytes);
        read.is_the_last
    }

    pub fn until(&mut self, last: &str) -> String {
        while !self.text().contains(last) {
            assert!(!self.read(), "the output ended with {:?}", self.text());
        }
        self.text()
    }

    pub fn write(&mut self, bytes: &[u8]) {
        let mut rest = bytes;
        while !rest.is_empty() {
            assert!(is_writable_within(&self.terminal, PATIENCE));
            let count = self.terminal.write(rest).unwrap();
            rest = &rest[count..];
        }
    }

    pub fn end(&mut self) -> End {
        while !self.read() {}
        assert!(becomes_readable(&self.woken_at_the_end));
        match self.program.change() {
            Some(Change::Ended(end)) => end,
            other => panic!("{other:?} was told in place of the end"),
        }
    }
}
