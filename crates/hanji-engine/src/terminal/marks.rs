use super::{ScreenInUse, Terminal};

const FURTHER_ROW_OF_A_PROMPT: &[u8] = b"k=s";
const PROMPT_THAT_IS_NOT_DRAWN_AGAIN: &[u8] = b"redraw=0";

impl Terminal {
    pub(super) fn obey_a_mark_of_the_shell(&mut self, parts: &[u8]) {
        let mut parts = parts.split(|byte| *byte == b';');
        match parts.next() {
            Some(b"A") => {
                if !parts.clone().any(|part| part == FURTHER_ROW_OF_A_PROMPT) {
                    self.a_command_changed(b'A');
                    self.begin_a_line_for_the_prompt();
                    self.note_the_prompt(!parts.any(|part| part == PROMPT_THAT_IS_NOT_DRAWN_AGAIN));
                }
            }
            Some(b"C") => {
                self.main.grid.note_the_prompt(None);
                self.a_command_changed(b'C');
            }
            Some(b"D") => self.a_command_changed(b'D'),
            Some(_) | None => {}
        }
    }

    fn begin_a_line_for_the_prompt(&mut self) {
        if self.cursor.place.column > 0 {
            self.step_down();
            self.go_to_column(0);
        }
        self.end_the_row_above(self.cursor.place.row);
    }

    fn note_the_prompt(&mut self, is_drawn_again: bool) {
        let row = match self.in_use {
            ScreenInUse::Main if is_drawn_again => Some(self.cursor.place.row),
            ScreenInUse::Main | ScreenInUse::Alternate => None,
        };
        self.main.grid.note_the_prompt(row);
    }
}
