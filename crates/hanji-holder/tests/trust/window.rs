#![cfg(test)]

use std::io::{Read, Write};

use hanji_protocol::answer::Outcome;
use hanji_protocol::closing::Reason;
use hanji_protocol::first::FirstMessage;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{Numbering, RequestNumber, Room, Size, TerminalNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::row::{Cell, Row};
use hanji_protocol::screen::Screen;
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, TabChange};
use hanji_protocol::versions::SPOKEN;
use hanji_protocol::viewer::{FromViewer, Input, InputSource, ReadHistory, Show, Shown, Taken};

use crate::on_this_system::{FOLDER_OF_THE_SYSTEM, SHELL};
use crate::way::Way;
use crate::world::{PATIENCE, World};

pub const ROOM: Room = Room {
    size: Size {
        columns: 80,
        rows: 24,
    },
    width_of_a_cell: 8,
    height_of_a_cell: 16,
};

pub struct Window {
    stream: Way,
    came: Vec<u8>,
    got: Vec<FromHolder>,
    requests: u64,
    is_closed: bool,
}

fn text_of(row: &Row) -> String {
    row.stretches
        .iter()
        .flat_map(|stretch| &stretch.cells)
        .filter_map(|cell| match cell {
            Cell::Empty => Some(' '),
            Cell::OneCell(character) | Cell::FirstOfTwo(character) => Some(*character),
            Cell::SecondOfTwo => None,
        })
        .collect()
}

pub fn shows(screen: &Screen, (terminal, text): (TerminalNumber, &str)) -> bool {
    screen.terminal == terminal
        && screen
            .rows
            .iter()
            .any(|changed| text_of(&changed.row).contains(text))
}

impl Window {
    pub fn that_begins_with(world: &World, purpose: Purpose) -> Self {
        let stream = Way::to(&world.door_for_viewers(), PATIENCE);
        let first = FirstMessage {
            versions: SPOKEN,
            purpose,
            version_of_the_program: "0.0.1".to_owned(),
        };
        let mut window = Self {
            stream,
            came: Vec::new(),
            got: Vec::new(),
            requests: 0,
            is_closed: false,
        };
        window.sends(&first.to_bytes().unwrap());
        window
    }

    pub fn attached_to(world: &World) -> Self {
        let mut window = Self::that_begins_with(world, Purpose::Attach);
        window.until("the list of the tabs", |message| {
            matches!(message, FromHolder::Tabs(_))
        });
        window
    }

    pub fn sends(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).unwrap();
    }

    fn hear(&mut self) {
        let mut bytes = vec![0; 65_536];
        let count = self.stream.read(&mut bytes).unwrap();
        self.is_closed = count == 0;
        self.came.extend(&bytes[..count]);
        while let Some((message, rest)) = message_at_the_start(&self.came).unwrap() {
            let (message, rest) = (FromHolder::read(message).unwrap(), rest.to_vec());
            self.came = rest;
            if let FromHolder::Screen(screen) = &message
                && !screen.more_follows
            {
                let taken = FromViewer::Taken(Taken {
                    terminal: screen.terminal,
                    sequence: screen.sequence,
                });
                self.sends(&taken.to_bytes().unwrap());
            }
            self.got.push(message);
        }
    }

    fn until(&mut self, what: &str, is_it: impl Fn(&FromHolder) -> bool) {
        while !self.got.iter().any(&is_it) {
            assert!(!self.is_closed, "closed in place of {what}");
            self.hear();
        }
    }

    pub fn until_it_is_closed(&mut self) {
        while !self.is_closed {
            self.hear();
        }
    }

    pub fn is_closed_for(&mut self, reason: &Reason) -> bool {
        self.until_it_is_closed();
        self.got.iter().any(
            |message| matches!(message, FromHolder::Closing(closing) if closing.reason == *reason),
        )
    }

    pub fn was_told_of_the_records(&self) -> bool {
        self.got
            .iter()
            .any(|message| matches!(message, FromHolder::Records(_)))
    }

    fn asks(&mut self, make: impl FnOnce(RequestNumber) -> FromViewer) -> RequestNumber {
        self.requests += 1;
        let request = RequestNumber(self.requests);
        self.sends(&make(request).to_bytes().unwrap());
        request
    }

    pub fn opens_lines(&mut self, lines: &str) -> TerminalNumber {
        let request = self.asks(|request| {
            FromViewer::ChangeTabs(ChangeTabs {
                request,
                change: TabChange::Open(Opening {
                    folder: FOLDER_OF_THE_SYSTEM.to_owned(),
                    start: Command {
                        program: SHELL.to_owned(),
                        arguments: vec!["-c".to_owned(), lines.to_owned()],
                    },
                    resume: None,
                    room: ROOM,
                    only_when_there_is_none: false,
                }),
            })
        });
        self.until("a tab that was opened", |message| {
            matches!(
                message,
                FromHolder::Answer(answer)
                    if answer.request == request
                        && matches!(answer.outcome, Outcome::AcceptedWithTab(_))
            )
        });
        self.got
            .iter()
            .rev()
            .find_map(|message| {
                if let FromHolder::Tabs(tabs) = message {
                    tabs.first().map(|tab| tab.agent)
                } else {
                    None
                }
            })
            .unwrap()
    }

    pub fn shows(&mut self, terminal: TerminalNumber) {
        self.asks(|request| {
            FromViewer::Show(Show {
                request,
                terminals: vec![Shown {
                    terminal,
                    room: ROOM,
                    since: None,
                }],
            })
        });
    }

    pub fn types(&mut self, terminal: TerminalNumber, text: &str) {
        let input = FromViewer::Input(Input {
            terminal,
            source: InputSource::Typed,
            known_refusals_with_input_full: 0,
            bytes: text.as_bytes().to_vec(),
        });
        self.sends(&input.to_bytes().unwrap());
    }

    pub fn until_it_shows(&mut self, terminal: TerminalNumber, text: &str) {
        self.until(text, |message| {
            matches!(message, FromHolder::Screen(screen) if shows(screen, (terminal, text)))
        });
    }

    pub fn reads_the_history(&mut self, terminal: TerminalNumber) {
        let request = self.asks(|request| {
            FromViewer::ReadHistory(ReadHistory {
                request,
                terminal,
                numbering: Numbering(0),
                first_row: 0,
                count: 1,
            })
        });
        self.until("an answer to a reading", |message| {
            matches!(message, FromHolder::History(history) if history.request == request)
                || matches!(message, FromHolder::Answer(answer) if answer.request == request)
        });
    }
}
