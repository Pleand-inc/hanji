#![cfg(test)]

use std::io::Write;
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::time::{Duration, Instant};

use crate::commands_of_an_agent::PROGRAM;
use crate::world::World;

pub const LONGEST_CALL: Duration = Duration::from_secs(10);

pub struct Call {
    process: Child,
    input: Option<ChildStdin>,
    began: Instant,
}

pub struct Ended {
    output: Output,
    pub took: Duration,
}

impl Call {
    pub fn with_words(world: &World, words: &[&str]) -> Self {
        let began = Instant::now();
        let mut process = Command::new(PROGRAM)
            .args(["send-text", "--folder"])
            .arg(&world.plan.folder)
            .args(words)
            .env_remove("HANJI_AGENT_SECRET")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = process.stdin.take();
        Self {
            process,
            input,
            began,
        }
    }

    pub fn for_the_session(world: &World, session: &str) -> Self {
        Self::with_words(world, &["--session", session])
    }

    pub fn with_the_text(world: &World, session: &str, text: &str) -> Self {
        let mut call = Self::for_the_session(world, session);
        call.gives(text.as_bytes());
        call.ends_its_input();
        call
    }

    pub fn gives(&mut self, input: &[u8]) {
        let given = self.input.as_mut().unwrap().write_all(input);
        given.unwrap_or_default();
    }

    pub fn ends_its_input(&mut self) {
        drop(self.input.take());
    }

    pub fn end(self) -> Ended {
        let output = self.process.wait_with_output().unwrap();
        let took = self.began.elapsed();
        drop(self.input);
        Ended { output, took }
    }
}

impl Ended {
    fn only_line_of_its_errors(&self) -> String {
        let errors = String::from_utf8(self.output.stderr.clone()).unwrap();
        assert_eq!(self.output.status.code(), Some(1), "{errors}");
        assert_eq!(self.output.stdout, b"");
        assert_eq!(errors.lines().count(), 1, "{errors}");
        errors
    }

    pub fn was_taken_in_silence(&self) {
        let errors = String::from_utf8_lossy(&self.output.stderr);
        assert_eq!(self.output.status.code(), Some(0), "{errors}");
        assert_eq!(self.output.stdout, b"");
        assert_eq!(errors, "");
    }

    pub fn failed_with(&self, name: &str) {
        let line = self.only_line_of_its_errors();
        assert_eq!(line.split_whitespace().last(), Some(name), "{line}");
    }

    pub fn failed_in_time_with(&self, name: &str) {
        self.failed_with(name);
        assert!(self.took < LONGEST_CALL, "{:?}", self.took);
    }

    pub fn failed_and_named(&self, word: &str) {
        let line = self.only_line_of_its_errors();
        assert!(line.contains(word), "{line}");
    }
}
