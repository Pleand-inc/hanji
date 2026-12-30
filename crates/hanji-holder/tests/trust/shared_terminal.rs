#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::viewer::{FromViewer, Input, InputSource};

use crate::relay_of_a_test::Guest;
use crate::visit::Visit;
use crate::window::Window;
use crate::world::World;

const LINE_OF_THE_WINDOW: &str = "of the window";

pub struct SharedTerminal {
    window: Window,
    number: TerminalNumber,
    read: PathBuf,
}

pub fn typed(terminal: TerminalNumber, text: &str) -> Vec<u8> {
    let input = FromViewer::Input(Input {
        terminal,
        source: InputSource::Typed,
        known_refusals_with_input_full: 0,
        bytes: text.as_bytes().to_vec(),
    });
    input.to_bytes().unwrap()
}

impl SharedTerminal {
    pub fn in_the(world: &World) -> Self {
        fs::write(world.base.join(".zshrc"), "").unwrap();
        let read = world.base.join("read");
        let mut window = Window::attached_to(world);
        let number = window.opens_lines(&format!(
            "while read line; do echo \"$line\" >> '{}'; echo \"got $line.\"; done",
            read.display()
        ));
        window.shows(number);
        Self {
            window,
            number,
            read,
        }
    }

    pub fn is_typed_into(&self, visit: &mut Visit, (relay, line): (&Guest, &str)) {
        visit.writes(&typed(self.number, &format!("{line}\n")));
        visit.sends(relay);
    }

    pub fn reads(&mut self, visit: &mut Visit, (relay, line): (&Guest, &str)) {
        self.is_typed_into(visit, (relay, line));
        self.window
            .until_it_shows(self.number, &format!("got {line}."));
    }

    pub fn goes_on_after_reading_only(&mut self, lines: &[&str]) {
        self.window
            .types(self.number, &format!("{LINE_OF_THE_WINDOW}\n"));
        self.window
            .until_it_shows(self.number, &format!("got {LINE_OF_THE_WINDOW}."));
        let read = fs::read_to_string(&self.read).unwrap();
        assert_eq!(
            read.lines().collect::<Vec<_>>(),
            [lines, &[LINE_OF_THE_WINDOW]].concat()
        );
    }
}
