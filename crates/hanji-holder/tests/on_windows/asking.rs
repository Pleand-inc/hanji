#![cfg(test)]

use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::{Room, TerminalNumber};
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, TabChange};
use hanji_protocol::terminal::Status;
use hanji_protocol::viewer::{FromViewer, Input, InputSource, NewRoom, Start};

use crate::viewer::{Viewer, room};

const FOLDER_OF_THE_TABS: &str = r"C:\Windows";

fn opening(words: &[&str]) -> Opening {
    Opening {
        folder: FOLDER_OF_THE_TABS.to_owned(),
        start: Command {
            program: words[0].to_owned(),
            arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
        },
        resume: None,
        room: room(80, 24),
        only_when_there_is_none: false,
    }
}

impl Viewer {
    pub fn asks_to_open(&mut self, words: &[&str]) -> Outcome {
        self.ask(|request| {
            FromViewer::ChangeTabs(ChangeTabs {
                request,
                change: TabChange::Open(opening(words)),
            })
        })
    }

    pub fn opens(&mut self, words: &[&str]) -> TerminalNumber {
        let outcome = self.asks_to_open(words);
        let Outcome::AcceptedWithTab(number) = outcome else {
            panic!("no tab was opened: {outcome:?}");
        };
        let tabs = self.tabs.as_deref().unwrap();
        let tab = tabs.iter().find(|tab| tab.number == number).unwrap();
        let terminal = tab.agent;
        self.shows(terminal);
        terminal
    }

    pub fn closes_the_tab_of(&mut self, terminal: TerminalNumber) {
        let tabs = self.tabs.as_deref().unwrap();
        let tab = tabs.iter().find(|tab| tab.agent == terminal).unwrap();
        let change = TabChange::Close {
            tab: tab.number,
            is_confirmed: true,
        };
        let outcome = self.ask(|request| FromViewer::ChangeTabs(ChangeTabs { request, change }));
        assert_eq!(outcome, Outcome::Accepted);
        self.until("the end of the tab", |viewer| {
            let tabs = viewer.tabs.as_deref().unwrap();
            tabs.iter().all(|tab| tab.agent != terminal)
        });
    }

    pub fn until_it_reports(&mut self, terminal: TerminalNumber, status: Status) {
        self.until("a state of the program", |viewer| {
            viewer.told_of(terminal).is_some_and(|told| {
                told.records
                    .iter()
                    .any(|record| record.id.is_none() && record.status == status)
            })
        });
    }

    pub fn starts_again(&mut self, terminal: TerminalNumber) -> Outcome {
        self.ask(|request| {
            FromViewer::Start(Start {
                request,
                terminal,
                room: room(80, 24),
            })
        })
    }

    pub fn has_room(&mut self, terminal: TerminalNumber, room: Room) {
        self.send(&FromViewer::Size(NewRoom { terminal, room }));
    }

    pub fn types(&mut self, terminal: TerminalNumber, text: &str) {
        self.send(&FromViewer::Input(Input {
            terminal,
            source: InputSource::Typed,
            known_refusals_with_input_full: 0,
            bytes: text.as_bytes().to_vec(),
        }));
    }
}
