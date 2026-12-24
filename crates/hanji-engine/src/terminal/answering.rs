use super::joining::Joining;
use super::sequences::{INSERTING, value_at};
use super::{Place, ScreenInUse, Terminal};
use crate::input_modes::{KeyForm, MouseForm, MouseReports};
use crate::reader::Sequence;
use crate::replies::{ColorOf, EndOfAnOsc, ModeState, Reply};

impl Terminal {
    pub(super) fn answer(&mut self, reply: Reply) {
        self.with_room(|terminal| Ok(terminal.replies.add(reply)?));
    }

    pub(super) fn obey_a_sequence_beside_the_screen(&mut self, sequence: &Sequence, last: u8) {
        let first = value_at(sequence, 0);
        match (sequence.mark(), sequence.intermediates(), last) {
            (None, [], b'c') if first == 0 => self.answer(Reply::Attributes),
            (Some(b'>'), [], b'c') if first == 0 => self.answer(Reply::SecondAttributes),
            (Some(b'>'), [], b'q') if first == 0 => self.answer(Reply::Version),
            (None, [], b'n') if first == 5 => self.answer(Reply::Ready),
            (None, [], b'n') if first == 6 => {
                self.answer(Reply::PlaceOfTheCursor(
                    self.place_of_the_cursor_as_counted(),
                ));
            }
            (None, [], b't') if first == 18 => self.answer(Reply::Size(self.size)),
            (None, [b'$'], b'p') => {
                self.answer(Reply::Mode(first, self.state_of_a_mode(first)));
            }
            (Some(b'?'), [b'$'], b'p') => {
                self.answer(Reply::PrivateMode(
                    first,
                    self.state_of_a_private_mode(first),
                ));
            }
            (None, [b' '], b'q') => {
                self.cursor_look = self.cursor_look.with_the_shape_numbered(first);
            }
            (Some(b'>'), [], b'm') => self.set_the_level_of_the_other_keys(sequence),
            (Some(b'?'), [], b'u') if first == 0 => {
                self.answer(Reply::KeyboardFlags(self.keyboard_flags()));
            }
            (Some(b'>'), [], b'u') => self.put_keyboard_flags_on_the_stack(sequence),
            (Some(b'<'), [], b'u') => self.take_keyboard_flags_off_the_stack(sequence),
            (Some(b'='), [], b'u') => self.change_the_keyboard_flags(sequence),
            _ => {}
        }
    }

    fn place_of_the_cursor_as_counted(&self) -> Place {
        let Place { row, column } = self.cursor.place;
        let first_row = if self.modes.places_count_from_the_margins {
            self.margins.first
        } else {
            0
        };
        Place {
            row: row.saturating_sub(first_row),
            column,
        }
    }

    fn state_of_a_mode(&self, mode: u16) -> ModeState {
        if mode == INSERTING {
            ModeState::of(self.modes.inserts)
        } else {
            ModeState::NotNamed
        }
    }

    fn state_of_a_private_mode(&self, mode: u16) -> ModeState {
        let is_set = match mode {
            1 => self.input_modes.cursor_keys == KeyForm::Application,
            6 => self.modes.places_count_from_the_margins,
            7 => self.modes.wraps,
            12 => self.cursor_look.blinks,
            25 => self.cursor_look.is_shown,
            47 | 1047 | 1049 => self.in_use == ScreenInUse::Alternate,
            66 => self.input_modes.keypad == KeyForm::Application,
            1000 => self.input_modes.mouse == MouseReports::Presses,
            1002 => self.input_modes.mouse == MouseReports::PressesAndDrags,
            1003 => self.input_modes.mouse == MouseReports::AllMotion,
            1004 => self.input_modes.focus_is_reported,
            1006 => self.input_modes.mouse_form == MouseForm::Sgr,
            1007 => self.input_modes.wheel_sends_cursor_keys,
            1048 => self.screen().saved_cursor.is_some(),
            2004 => self.input_modes.paste_is_marked,
            2026 => self.holds_a_picture(),
            2027 => self.joining == Joining::IntoClusters,
            _ => return ModeState::NotNamed,
        };
        ModeState::of(is_set)
    }

    pub(super) fn answer_with_a_color(&mut self, of: ColorOf, end: EndOfAnOsc) {
        let color = match of {
            ColorOf::Text => self.viewer_colors.text,
            ColorOf::Background => self.viewer_colors.background,
        };
        if let Some(color) = color {
            self.answer(Reply::Color(of, color, end));
        }
    }

    pub(super) fn answer_with_a_setting(&mut self, setting: &[u8]) {
        self.answer(match setting {
            b"m" => Reply::Look(self.pen.look()),
            b" q" => Reply::ShapeOfTheCursor(self.cursor_look),
            b"r" => Reply::Margins(self.margins),
            _ => Reply::NoSuchSetting,
        });
    }
}
