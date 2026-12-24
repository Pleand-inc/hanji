use super::{KeyForm, Span, Terminal};
use crate::character_sets::{CharacterSet, Slot};
use crate::look_reading::look_after;
use crate::pen::Pen;
use crate::reader::Sequence;

const BELL: u8 = 0x07;
pub(super) const BACKSPACE: u8 = 0x08;
const TAB: u8 = 0x09;
const LINE_FEED: u8 = 0x0A;
const FORM_FEED: u8 = 0x0C;
pub(super) const CARRIAGE_RETURN: u8 = 0x0D;
const SHIFT_OUT: u8 = 0x0E;
const SHIFT_IN: u8 = 0x0F;

pub(super) const INSERTING: u16 = 4;

impl Terminal {
    pub(super) fn obey_a_control(&mut self, byte: u8) {
        self.forget_the_points_that_are_lacked();
        match byte {
            BELL => self.bell_rang = true,
            BACKSPACE => self.go_left(1),
            TAB => self.go_to_a_later_stop(1),
            LINE_FEED..=FORM_FEED => self.step_down(),
            CARRIAGE_RETURN => self.go_to_column(0),
            SHIFT_OUT => self.sets.choose(Slot::Second),
            SHIFT_IN => self.sets.choose(Slot::First),
            _ => {}
        }
    }

    pub(super) fn obey_an_escape(&mut self, last: u8) {
        self.forget_the_points_that_are_lacked();
        let sequence = *self.reader.sequence();
        match (sequence.intermediates(), last) {
            ([], b'7') => self.save_the_cursor(),
            ([], b'8') => self.restore_the_cursor(),
            ([], b'D') => self.step_down(),
            ([], b'E') => {
                self.step_down();
                self.go_to_column(0);
            }
            ([], b'H') => self.tab_stops.set(self.cursor.place.column, true),
            ([], b'M') => self.step_up(),
            ([], b'c') => self.reset_fully(),
            ([], b'=') => self.set_the_form_of_the_keypad(KeyForm::Application),
            ([], b'>') => self.set_the_form_of_the_keypad(KeyForm::Usual),
            ([b'('], letter) => self.sets.fill(Slot::First, CharacterSet::named_by(letter)),
            ([b')'], letter) => self.sets.fill(Slot::Second, CharacterSet::named_by(letter)),
            _ => {}
        }
    }

    pub(super) fn obey_a_control_sequence(&mut self, last: u8) {
        self.forget_the_points_that_are_lacked();
        let read = self.reader.sequence();
        if let (None, [], b'm') = (read.mark(), read.intermediates(), last) {
            self.pen = Pen::with(look_after(self.pen.look(), read.parameters()));
            return;
        }
        let sequence = *read;
        match (sequence.mark(), sequence.intermediates(), last) {
            _ if has_a_colon(&sequence) || has_too_many_parameters(&sequence, last) => {}
            (None, [], b'h' | b'l') => self.set_modes(&sequence, last == b'h'),
            (Some(b'?'), [], b'h' | b'l') => self.set_private_modes(&sequence, last == b'h'),
            (None, [b'!'], b'p') => self.reset_softly(),
            (None, [], _) => self.obey_a_plain_sequence(&sequence, last),
            _ => self.obey_a_sequence_beside_the_screen(&sequence, last),
        }
    }

    fn obey_a_plain_sequence(&mut self, sequence: &Sequence, last: u8) {
        let count = number_at(sequence, 0);
        match last {
            b'@' => self.insert_a_count_of_cells(count),
            b'A' => self.go_up(count),
            b'B' | b'e' => self.go_down(count),
            b'C' | b'a' => self.go_right(count),
            b'D' => self.go_left(count),
            b'E' => {
                self.go_down(count);
                self.go_to_column(0);
            }
            b'F' => {
                self.go_up(count);
                self.go_to_column(0);
            }
            b'G' | b'`' => self.go_to_column(self.column_named(count)),
            b'H' | b'f' => {
                self.go_to_row(self.row_named(count));
                self.go_to_column(self.column_named(number_at(sequence, 1)));
            }
            b'I' => self.go_to_a_later_stop(count),
            b'J' => self.erase_a_part_of_the_screen(choice_of(sequence)),
            b'K' => self.erase_a_part_of_the_row(choice_of(sequence)),
            b'L' => self.insert_rows(count),
            b'M' => self.delete_rows(count),
            b'P' => self.delete_a_count_of_cells(count),
            b'S' => self.scroll_up(count),
            b'T' => self.scroll_down(count),
            b'X' => self.erase_a_count_of_cells(count),
            b'Z' => self.go_to_an_earlier_stop(count),
            b'b' => self.repeat_the_last_character(count),
            b'd' => self.go_to_row(self.row_named(count)),
            b'g' => self.take_tab_stops_away(choice_of(sequence)),
            b'r' => self.set_the_margins(sequence),
            b's' if sequence.parameters().is_empty() => self.save_the_cursor(),
            b'u' => self.restore_the_cursor(),
            _ => self.obey_a_sequence_beside_the_screen(sequence, last),
        }
    }

    fn erase_a_part_of_the_screen(&mut self, choice: u16) {
        match choice {
            0 => self.erase_the_screen_from_the_cursor_on(),
            1 => self.erase_the_screen_up_to_the_cursor(),
            2 => self.erase_the_screen(),
            3 => self.clear_the_history(),
            _ => {}
        }
    }

    fn erase_a_part_of_the_row(&mut self, choice: u16) {
        match choice {
            0 => self.erase_the_row_from_the_cursor_on(),
            1 => self.erase_the_row_up_to_the_cursor(),
            2 => self.erase_the_row(),
            _ => {}
        }
    }

    fn take_tab_stops_away(&mut self, choice: u16) {
        match choice {
            0 => self.tab_stops.set(self.cursor.place.column, false),
            3 => self.tab_stops.take_all_away(),
            _ => {}
        }
    }

    fn set_the_margins(&mut self, sequence: &Sequence) {
        let top = number_at(sequence, 0);
        let bottom = match value_at(sequence, 1) {
            0 => self.size.rows,
            asked => asked.min(self.size.rows),
        };
        if top < bottom {
            self.margins = Span {
                first: top - 1,
                end: bottom,
            };
            self.go_to_the_first_place();
        }
    }

    fn set_modes(&mut self, sequence: &Sequence, on: bool) {
        for mode in sequence.parameters() {
            if mode.value == INSERTING {
                self.modes.inserts = on;
            }
        }
    }

    fn set_private_modes(&mut self, sequence: &Sequence, on: bool) {
        for mode in sequence.parameters() {
            self.set_a_private_mode(mode.value, on);
        }
    }

    fn set_a_private_mode(&mut self, mode: u16, on: bool) {
        match (mode, on) {
            (6, on) => {
                self.modes.places_count_from_the_margins = on;
                self.go_to_the_first_place();
            }
            (7, on) => self.set_the_wrapping(on),
            (47 | 1047, true) => self.enter_the_alternate_screen(),
            (47 | 1047, false) => self.leave_the_alternate_screen(),
            (1048, true) => self.save_the_cursor(),
            (1048, false) => self.restore_the_cursor(),
            (1049, true) => self.enter_the_alternate_screen_with_the_cursor_saved(),
            (1049, false) => self.leave_the_alternate_screen_and_restore_the_cursor(),
            (2026, true) => self.begin_a_picture(),
            (2026, false) => self.end_the_picture(),
            (2027, on) => self.set_the_joining(on),
            (mode, on) => self.set_a_mode_of_input(mode, on),
        }
    }
}

fn has_a_colon(sequence: &Sequence) -> bool {
    sequence
        .parameters()
        .iter()
        .any(|parameter| parameter.after_a_colon)
}

fn has_too_many_parameters(sequence: &Sequence, last: u8) -> bool {
    let parameters = sequence.parameters();
    let given = match parameters.split_last() {
        Some((end, before_it)) if !end.given => before_it.len(),
        Some(_) | None => parameters.len(),
    };
    most_parameters_of(sequence, last).is_some_and(|most| given > most)
}

fn most_parameters_of(sequence: &Sequence, last: u8) -> Option<usize> {
    match (sequence.mark(), sequence.intermediates(), last) {
        (None, [], b'c' | b'h' | b'l' | b'u') => None,
        (None, [], b'H' | b'f' | b'r') | (Some(b'>'), [], b'm') => Some(2),
        (None, [], _) | (None, [b' '], b'q') | (None | Some(b'?'), [b'$'], b'p') => Some(1),
        (None, [b'!'], b'p') => Some(0),
        _ => None,
    }
}

pub(super) fn value_at(sequence: &Sequence, place: usize) -> u16 {
    sequence
        .parameters()
        .get(place)
        .map_or(0, |parameter| parameter.value)
}

pub(super) fn number_at(sequence: &Sequence, place: usize) -> u16 {
    value_at(sequence, place).max(1)
}

fn choice_of(sequence: &Sequence) -> u16 {
    value_at(sequence, 0)
}
