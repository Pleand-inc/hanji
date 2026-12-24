use std::mem;

use super::Terminal;
use crate::cursor_look::CursorLook;
use crate::directory::Directory;
use crate::input_modes::{InputModes, KeyForm, ModifyOtherKeys};
use crate::keyboard_stack::KeyboardStack;
use crate::statuses::StatusRecord;
use crate::viewer_colors::ViewerColors;

impl Terminal {
    pub fn set_the_colors_of_the_viewer(&mut self, colors: ViewerColors) {
        self.viewer_colors = colors;
    }

    pub fn take_the_replies(&mut self) -> Vec<u8> {
        self.replies.hand_out()
    }

    pub fn take_the_copied_text(&mut self) -> Option<String> {
        self.copied_text.take()
    }

    pub fn take_the_bell(&mut self) -> bool {
        mem::take(&mut self.bell_rang)
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn directory(&self) -> Option<&Directory> {
        self.directory.as_ref()
    }

    #[must_use]
    pub fn input_modes(&self) -> InputModes {
        self.input_modes
    }

    #[must_use]
    pub fn keyboard_flags(&self) -> u8 {
        self.screen().keyboard.flags()
    }

    #[must_use]
    pub fn cursor_look(&self) -> CursorLook {
        self.cursor_look
    }

    #[must_use]
    pub fn status_records(&self) -> &[StatusRecord] {
        self.statuses.all()
    }

    pub(super) fn set_the_keys_and_the_look_of_the_cursor_back(&mut self) {
        self.input_modes = InputModes {
            cursor_keys: KeyForm::default(),
            keypad: KeyForm::default(),
            modify_other_keys: ModifyOtherKeys::default(),
            ..self.input_modes
        };
        self.cursor_look = CursorLook::default();
    }

    pub(super) fn forget_what_the_program_told(&mut self) {
        self.title = String::new();
        self.directory = None;
        self.links.forget_all();
        self.open_link = None;
        self.statuses.forget_all();
        self.start_of_the_command = None;
        self.input_modes = InputModes::default();
        self.cursor_look = CursorLook::default();
        self.main.keyboard = KeyboardStack::default();
        self.alternate.keyboard = KeyboardStack::default();
    }
}
