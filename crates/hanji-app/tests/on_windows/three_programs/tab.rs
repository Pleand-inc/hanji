#![cfg(test)]

use hanji_protocol::look::Look;
use hanji_protocol::numbers::{Size, TerminalNumber};
use hanji_protocol::screen::Cursor;
use hanji_protocol::terminal::End;
use hanji_system::Endpoint;

use crate::stage::{Stage, wait_until};
use crate::viewer::{Viewer, text_of};

pub struct Tab {
    viewer: Viewer,
    terminal: TerminalNumber,
}

fn row_of_the_prompt(lines: &[String]) -> &str {
    let mut from_the_lowest = lines.iter().rev();
    from_the_lowest
        .find(|line| !line.is_empty())
        .map_or("", String::as_str)
}

impl Tab {
    pub fn of(stage: &Stage) -> Self {
        let place = stage.file_of_the_pipe();
        wait_until("a holder that listens", || {
            Endpoint::connect(&place).is_ok()
        });
        let mut viewer = Viewer::attached_at(&place);
        viewer.until("a tab", |viewer| viewer.tabs != Some(Vec::new()));
        let tabs = viewer.tabs.as_deref().unwrap();
        assert_eq!(tabs.len(), 1);
        let terminal = tabs[0].agent;
        viewer.shows(terminal);
        Self { viewer, terminal }
    }

    pub fn until_the_row_of_the_prompt(&mut self, what: &str, is_so: impl Fn(&str) -> bool) {
        let terminal = self.terminal;
        self.viewer.until(what, |viewer| {
            is_so(row_of_the_prompt(&viewer.lines(terminal)))
        });
    }

    pub fn until_it_shows_a_prompt(&mut self) {
        self.until_the_row_of_the_prompt("a prompt", |row| row.ends_with('>'));
    }

    pub fn until_it_has_the_line(&mut self, line: &str) {
        self.viewer.until_it_has_the_line(self.terminal, line);
    }

    pub fn until_it_shows(&mut self, text: &str) {
        self.viewer.until_it_shows(self.terminal, text);
    }

    pub fn until_it_ended(&mut self) -> End {
        self.viewer.until_it_ended(self.terminal)
    }

    pub fn until_it_runs_again(&mut self) {
        let terminal = self.terminal;
        self.viewer.until("a program that runs again", |viewer| {
            viewer.end(terminal).is_none()
        });
    }

    pub fn until_it_has_another_size_than(&mut self, before: Size) {
        let terminal = self.terminal;
        self.viewer.until("another size", |viewer| {
            viewer
                .screen(terminal)
                .is_some_and(|screen| screen.size != before)
        });
    }

    pub fn size(&self) -> Size {
        self.viewer.screen(self.terminal).unwrap().size
    }

    pub fn cursor(&self) -> Cursor {
        self.viewer.screen(self.terminal).unwrap().cursor
    }

    pub fn lines(&self) -> Vec<String> {
        self.viewer.lines(self.terminal)
    }

    pub fn number_after(&self, word: &str) -> u16 {
        let lines = self.lines();
        let mut found = lines
            .iter()
            .filter_map(|line| line.trim().strip_prefix(word));
        found.next_back().unwrap().trim().parse().unwrap()
    }

    pub fn look_of(&self, word: &str) -> Look {
        let screen = self.viewer.screen(self.terminal).unwrap();
        let mut stretches = screen.rows.iter().flat_map(|row| &row.row.stretches);
        stretches
            .find(|stretch| text_of(&stretch.cells).trim() == word)
            .unwrap_or_else(|| panic!("no stretch of one look is {word}: {:?}", screen.rows))
            .style
            .look
    }
}
