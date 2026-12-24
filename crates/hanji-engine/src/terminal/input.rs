use super::Terminal;
use super::sequences::{number_at, value_at};
use crate::input_modes::{KeyForm, ModifyOtherKeys, MouseForm, MouseReports};
use crate::keyboard_stack::MOST_KEYBOARD_FLAGS;
use crate::reader::Sequence;

const RESOURCE_OF_THE_OTHER_KEYS: u16 = 4;
const LEVEL_THAT_IS_KEPT: u16 = 2;

impl Terminal {
    pub(super) fn set_a_mode_of_input(&mut self, mode: u16, on: bool) {
        match mode {
            1 => self.input_modes.cursor_keys = KeyForm::chosen_by(on),
            12 => self.cursor_look.blinks = on,
            25 => self.cursor_look.is_shown = on,
            66 => self.input_modes.keypad = KeyForm::chosen_by(on),
            1000 => self.set_the_mouse(MouseReports::Presses, on),
            1002 => self.set_the_mouse(MouseReports::PressesAndDrags, on),
            1003 => self.set_the_mouse(MouseReports::AllMotion, on),
            1004 => self.input_modes.focus_is_reported = on,
            1006 => {
                self.input_modes.mouse_form = if on { MouseForm::Sgr } else { MouseForm::Usual };
            }
            1007 => self.input_modes.wheel_sends_cursor_keys = on,
            2004 => self.input_modes.paste_is_marked = on,
            _ => {}
        }
    }

    fn set_the_mouse(&mut self, reports: MouseReports, on: bool) {
        self.input_modes.mouse = if on { reports } else { MouseReports::None };
    }

    pub(super) fn set_the_form_of_the_keypad(&mut self, form: KeyForm) {
        self.input_modes.keypad = form;
    }

    pub(super) fn set_the_level_of_the_other_keys(&mut self, sequence: &Sequence) {
        if value_at(sequence, 0) == RESOURCE_OF_THE_OTHER_KEYS {
            self.input_modes.modify_other_keys = if value_at(sequence, 1) == LEVEL_THAT_IS_KEPT {
                ModifyOtherKeys::Level2
            } else {
                ModifyOtherKeys::Level0
            };
        }
    }

    pub(super) fn put_keyboard_flags_on_the_stack(&mut self, sequence: &Sequence) {
        if let Some(flags) = keyboard_flags_in(sequence) {
            self.screen_mut().keyboard.put(flags);
        }
    }

    pub(super) fn take_keyboard_flags_off_the_stack(&mut self, sequence: &Sequence) {
        self.screen_mut().keyboard.take_off(number_at(sequence, 0));
    }

    pub(super) fn change_the_keyboard_flags(&mut self, sequence: &Sequence) {
        let Some(flags) = keyboard_flags_in(sequence) else {
            return;
        };
        let keyboard = &mut self.screen_mut().keyboard;
        match number_at(sequence, 1) {
            1 => keyboard.replace(flags),
            2 => keyboard.replace(keyboard.flags() | flags),
            3 => keyboard.replace(keyboard.flags() & !flags),
            _ => {}
        }
    }
}

fn keyboard_flags_in(sequence: &Sequence) -> Option<u8> {
    u8::try_from(value_at(sequence, 0))
        .ok()
        .filter(|flags| *flags <= MOST_KEYBOARD_FLAGS)
}
