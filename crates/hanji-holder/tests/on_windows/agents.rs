#![cfg(test)]

use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::tabs::{ChangeTabs, Tab, TabChange};
use hanji_protocol::terminal::Status;
use hanji_protocol::viewer::{FromViewer, Show, Shown};

use crate::viewer::{Viewer, room};

pub const HOLDER: &str = env!("CARGO_BIN_EXE_hanji-holder");
pub const SECRET: &str = "HANJI_AGENT_SECRET";
pub const SAYS_ITS_SECRET: &str = "echo secret=%HANJI_AGENT_SECRET%";
const SAYS_THAT_IT_IS_IDLE_AND_ITS_SECRET: &str =
    "echo \x1b]7501;state=idle\x1b\\ & echo secret=%HANJI_AGENT_SECRET%";
const DIGITS_OF_A_SECRET: usize = 64;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct Agent {
    pub terminal: TerminalNumber,
    pub secret: String,
}

pub struct Ran {
    pub output: Output,
    pub took: Duration,
}

fn secret_told_in(line: &str) -> Option<&str> {
    let told = line.strip_prefix("secret=")?;
    let is_a_secret =
        told.len() == DIGITS_OF_A_SECRET && told.chars().all(|digit| digit.is_ascii_hexdigit());
    is_a_secret.then_some(told)
}

pub fn secrets_in(lines: &[String]) -> Vec<String> {
    let secrets = lines.iter().filter_map(|line| secret_told_in(line));
    secrets.map(str::to_owned).collect()
}

pub fn in_one_line(text: &str) -> String {
    text.replace('\n', "")
}

impl Viewer {
    pub fn until_it_tells_a_secret(&mut self, terminal: TerminalNumber) -> String {
        self.until("the secret of the agent terminal", |viewer| {
            !secrets_in(&viewer.lines(terminal)).is_empty()
        });
        secrets_in(&self.lines(terminal)).remove(0)
    }

    pub fn opens_an_agent_that_reads(&mut self) -> Agent {
        let terminal = self.opens(&["cmd.exe", "/k", SAYS_THAT_IT_IS_IDLE_AND_ITS_SECRET]);
        let secret = self.until_it_tells_a_secret(terminal);
        self.until_it_reports(terminal, Status::Idle);
        Agent { terminal, secret }
    }

    pub fn tab_of(&self, agent: TerminalNumber) -> &Tab {
        let tabs = self.tabs.as_deref().unwrap();
        tabs.iter().find(|tab| tab.agent == agent).unwrap()
    }

    pub fn texts_of_the_tab_of(&self, agent: TerminalNumber) -> (String, String) {
        let tab = self.tab_of(agent);
        (tab.name.clone(), tab.place.clone())
    }

    pub fn until_its_tab_has(&mut self, agent: TerminalNumber, (name, place): (&str, &str)) {
        self.until("the texts of the tab", |viewer| {
            let tab = viewer.tab_of(agent);
            tab.name == name && tab.place == place
        });
    }

    pub fn until_it_shows_in_one_line(&mut self, terminal: TerminalNumber, text: &str) {
        self.until(text, |viewer| {
            in_one_line(&viewer.text(terminal)).contains(text)
        });
    }

    pub fn opens_the_drawer_of(&mut self, agent: TerminalNumber) -> TerminalNumber {
        let tab = self.tab_of(agent).number;
        let opened = self.ask(|request| {
            FromViewer::ChangeTabs(ChangeTabs {
                request,
                change: TabChange::OpenDrawer {
                    tab,
                    room: room(80, 24),
                },
            })
        });
        assert_eq!(opened, Outcome::Accepted);
        self.until("the drawer of the tab", |viewer| {
            viewer.tab_of(agent).drawer.is_some()
        });
        let drawer = self.tab_of(agent).drawer.unwrap();
        self.shows_each(&[agent, drawer]);
        drawer
    }

    pub fn shows_each(&mut self, terminals: &[TerminalNumber]) {
        let shown = terminals.iter().map(|terminal| Shown {
            terminal: *terminal,
            room: room(80, 24),
            since: None,
        });
        let terminals = shown.collect();
        let outcome = self.ask(|request| FromViewer::Show(Show { request, terminals }));
        assert_eq!(outcome, Outcome::Accepted);
    }
}

pub fn command_of_the_holder(words: &[&str]) -> Command {
    let mut command = Command::new(HOLDER);
    command
        .args(words)
        .env_remove(SECRET)
        .creation_flags(CREATE_NO_WINDOW);
    command
}

pub fn run_with_the_input(mut command: Command, input: &[u8]) -> Ran {
    let begun = Instant::now();
    let mut running = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut end_of_the_input = running.stdin.take().unwrap();
    end_of_the_input.write_all(input).unwrap_or_default();
    drop(end_of_the_input);
    let output = running.wait_with_output().unwrap();
    Ran {
        output,
        took: begun.elapsed(),
    }
}

pub fn run_with_an_input_that_stays_open(mut command: Command, input: &[u8]) -> Ran {
    let begun = Instant::now();
    let mut running = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut end_of_the_input = running.stdin.take().unwrap();
    end_of_the_input.write_all(input).unwrap();
    end_of_the_input.flush().unwrap();
    let output = running.wait_with_output().unwrap();
    drop(end_of_the_input);
    Ran {
        output,
        took: begun.elapsed(),
    }
}

impl Ran {
    pub fn status(&self) -> Option<i32> {
        self.output.status.code()
    }

    pub fn errors(&self) -> String {
        String::from_utf8_lossy(&self.output.stderr).into_owned()
    }

    pub fn last_word(&self) -> String {
        let errors = self.errors();
        errors
            .split_whitespace()
            .last()
            .unwrap_or_default()
            .to_owned()
    }

    pub fn is_accepted_in_silence(&self) -> bool {
        self.status() == Some(0) && self.output.stdout.is_empty() && self.output.stderr.is_empty()
    }

    pub fn failed_with_one_line(&self) -> bool {
        self.status() == Some(1)
            && self.output.stdout.is_empty()
            && self.errors().trim_end().lines().count() == 1
    }
}
