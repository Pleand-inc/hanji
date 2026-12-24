use super::joining::Joining;
use super::{Modes, Place, ScreenInUse, Terminal, every_row_of};
use crate::cell::Cell;
use crate::character_sets::CharacterSets;
use crate::cursor::{Cursor, SavedCursor, Stand};
use crate::keyboard_stack::KeyboardStack;
use crate::look_table::{LookNumber, LookTable};
use crate::pen::Pen;
use crate::tab_stops::TabStops;

impl Terminal {
    pub(super) fn save_the_cursor(&mut self) {
        let saved = SavedCursor {
            place: self.cursor.place,
            stand: self.cursor.stand,
            came_into_the_row_by_the_wrap: self.cursor.came_into_the_row_by_the_wrap,
            look: self.pen.look(),
            sets: self.sets,
            places_count_from_the_margins: self.modes.places_count_from_the_margins,
        };
        self.screen_mut().saved_cursor = Some(saved);
    }

    pub(super) fn restore_the_cursor(&mut self) {
        let saved = self.screen().saved_cursor.unwrap_or_default();
        self.pen = Pen::with(saved.look);
        self.sets = saved.sets;
        self.modes.places_count_from_the_margins = saved.places_count_from_the_margins;
        let place = self.nearest_place_to(saved.place);
        self.go_to(place);
        self.cursor.came_into_the_row_by_the_wrap =
            place == saved.place && saved.came_into_the_row_by_the_wrap;
        if place == saved.place && place.column == self.size.last_column() {
            self.cursor.stand = self.stand_in_the_present_mode(saved.stand);
        }
    }

    fn nearest_place_to(&self, place: Place) -> Place {
        let row = place.row.min(self.size.last_row());
        Place {
            row: if self.modes.places_count_from_the_margins {
                row.clamp(
                    self.margins.first,
                    self.margins.end.saturating_sub(1).max(self.margins.first),
                )
            } else {
                row
            },
            column: place.column.min(self.size.last_column()),
        }
    }

    fn stand_in_the_present_mode(&self, stand: Stand) -> Stand {
        if stand == Stand::WrapPending && !self.modes.wraps {
            Stand::OnTheCharacterInTheLastColumn
        } else {
            stand
        }
    }

    pub(super) fn set_the_wrapping(&mut self, wraps: bool) {
        self.modes.wraps = wraps;
        self.cursor.stand = self.stand_in_the_present_mode(self.cursor.stand);
    }

    pub(super) fn enter_the_alternate_screen(&mut self) {
        if self.in_use == ScreenInUse::Alternate {
            return;
        }
        self.cursor_left_on_the_main_screen = self.cursor;
        self.switch_to(ScreenInUse::Alternate);
        self.empty_the_alternate_screen();
        self.alternate.keyboard = KeyboardStack::default();
        self.note_an_entry_of_the_alternate_screen(false);
    }

    pub(super) fn enter_the_alternate_screen_with_the_cursor_saved(&mut self) {
        if self.in_use == ScreenInUse::Main {
            self.save_the_cursor();
            self.enter_the_alternate_screen();
            self.note_an_entry_of_the_alternate_screen(true);
        }
    }

    pub(super) fn leave_the_alternate_screen(&mut self) {
        if self.in_use == ScreenInUse::Alternate {
            self.empty_the_alternate_screen();
            self.switch_to(ScreenInUse::Main);
        }
    }

    fn empty_the_alternate_screen(&mut self) {
        let every_row = every_row_of(self.size);
        self.grid_to_change(every_row)
            .clear(every_row, Cell::empty(LookNumber::DEFAULT));
        self.looks.note_that_a_look_may_be_unused();
    }

    pub(super) fn leave_the_alternate_screen_and_restore_the_cursor(&mut self) {
        if self.in_use == ScreenInUse::Alternate {
            self.leave_the_alternate_screen();
            self.restore_the_cursor();
        }
    }

    fn switch_to(&mut self, screen: ScreenInUse) {
        self.in_use = screen;
        self.cursor.came_into_the_row_by_the_wrap = false;
        let every_row = every_row_of(self.size);
        self.grid_to_change(every_row).count_as_changed(every_row);
    }

    pub(super) fn reset_softly(&mut self) {
        self.pen = Pen::default();
        self.sets = CharacterSets::default();
        self.modes = Modes::default();
        self.margins = every_row_of(self.size);
        self.screen_mut().saved_cursor = None;
        self.set_the_keys_and_the_look_of_the_cursor_back();
    }

    pub(super) fn reset_fully(&mut self) {
        self.end_the_picture();
        self.reset_softly();
        self.leave_the_alternate_screen();
        self.clear_rows(every_row_of(self.size));
        self.main.saved_cursor = None;
        self.alternate.saved_cursor = None;
        self.cursor = Cursor::default();
        self.tab_stops = TabStops::default();
        self.last_character = None;
        self.joining = Joining::default();
        self.looks = LookTable::default();
        self.history.clear();
        self.main.grid.note_the_prompt(None);
        self.forget_what_the_program_told();
    }
}
