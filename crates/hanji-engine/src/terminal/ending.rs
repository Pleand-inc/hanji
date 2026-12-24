use super::{ScreenInUse, Terminal};
use crate::input_modes::InputModes;
use crate::keyboard_stack::KeyboardStack;
use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter};

#[derive(Debug)]
pub struct StartOfACommand {
    input_modes: InputModes,
    keyboard: KeyboardStack,
    cursor_is_shown: bool,
}

#[derive(Debug, Default)]
pub struct EntryOfTheAlternateScreen {
    saved_the_cursor: bool,
    came_after_the_start_of_the_command: bool,
}

impl PartOfTheState for StartOfACommand {
    fn write_to(&self, state: &mut StateWriter) {
        self.input_modes.write_to(state);
        self.keyboard.write_to(state);
        self.cursor_is_shown.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            input_modes: InputModes::read_from(state)?,
            keyboard: KeyboardStack::read_from(state)?,
            cursor_is_shown: bool::read_from(state)?,
        })
    }
}

impl PartOfTheState for EntryOfTheAlternateScreen {
    fn write_to(&self, state: &mut StateWriter) {
        self.saved_the_cursor.write_to(state);
        self.came_after_the_start_of_the_command.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            saved_the_cursor: bool::read_from(state)?,
            came_after_the_start_of_the_command: bool::read_from(state)?,
        })
    }
}

impl Terminal {
    pub(super) fn note_an_entry_of_the_alternate_screen(&mut self, saved_the_cursor: bool) {
        self.entry_of_the_alternate_screen = EntryOfTheAlternateScreen {
            saved_the_cursor,
            came_after_the_start_of_the_command: true,
        };
    }

    pub(super) fn the_cursor_waits_for_the_end_of_the_alternate_screen(&self) -> bool {
        self.in_use == ScreenInUse::Alternate && self.entry_of_the_alternate_screen.saved_the_cursor
    }

    pub(super) fn a_command_changed(&mut self, mark: u8) {
        match mark {
            b'A' => {
                self.put_back_what_the_command_held();
                self.statuses.end_those_of_a_running_program();
            }
            b'C' => self.note_the_start_of_a_command(),
            b'D' => self.put_back_what_the_command_held(),
            _ => {}
        }
    }

    fn note_the_start_of_a_command(&mut self) {
        self.start_of_the_command = Some(StartOfACommand {
            input_modes: self.input_modes,
            keyboard: self.main.keyboard,
            cursor_is_shown: self.cursor_look.is_shown,
        });
        self.entry_of_the_alternate_screen
            .came_after_the_start_of_the_command = false;
    }

    fn put_back_what_the_command_held(&mut self) {
        let Some(start) = self.start_of_the_command.take() else {
            return;
        };
        self.end_the_picture();
        if self
            .entry_of_the_alternate_screen
            .came_after_the_start_of_the_command
        {
            self.leave_the_alternate_screen_as_it_was_entered();
        }
        self.input_modes = start.input_modes;
        self.main.keyboard = start.keyboard;
        self.cursor_look.is_shown = start.cursor_is_shown;
    }

    pub fn the_program_ended(&mut self) {
        self.begin_another_number();
        self.end_the_picture();
        self.start_of_the_command = None;
        self.leave_the_alternate_screen_as_it_was_entered();
        self.input_modes = InputModes::default();
        self.main.keyboard = KeyboardStack::default();
        self.alternate.keyboard = KeyboardStack::default();
        self.cursor_look.is_shown = true;
        self.statuses.end_those_of_a_running_program();
    }

    fn leave_the_alternate_screen_as_it_was_entered(&mut self) {
        match (
            self.in_use,
            self.entry_of_the_alternate_screen.saved_the_cursor,
        ) {
            (ScreenInUse::Main, _) => {}
            (ScreenInUse::Alternate, true) => {
                self.leave_the_alternate_screen_and_restore_the_cursor();
            }
            (ScreenInUse::Alternate, false) => self.leave_the_alternate_screen(),
        }
    }
}
