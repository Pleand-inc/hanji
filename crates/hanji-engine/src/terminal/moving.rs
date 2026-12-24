use super::{Place, Span, Terminal};
use crate::cursor::Stand;
use crate::row::End;
use hanji_engine_rules::{back_within, forward_within};

impl Terminal {
    pub(super) fn go_to(&mut self, place: Place) {
        if place.row != self.cursor.place.row {
            self.cursor.came_into_the_row_by_the_wrap = false;
        }
        self.cursor.place = place;
        self.cursor.stand = Stand::BeforeTheNextCharacter;
    }

    pub(super) fn go_to_row(&mut self, row: u16) {
        self.go_to(Place {
            row,
            ..self.cursor.place
        });
    }

    pub(super) fn go_to_column(&mut self, column: u16) {
        self.go_to(Place {
            column,
            ..self.cursor.place
        });
    }

    pub(super) fn go_to_the_first_place(&mut self) {
        self.go_to(Place {
            row: self.rows_that_places_name().first,
            column: 0,
        });
    }

    pub(super) fn row_named(&self, number: u16) -> u16 {
        let rows = self.rows_that_places_name();
        forward_within(
            rows.first,
            number.saturating_sub(1),
            rows.end.saturating_sub(1),
        )
    }

    pub(super) fn column_named(&self, number: u16) -> u16 {
        forward_within(0, number.saturating_sub(1), self.size.last_column())
    }

    fn rows_that_places_name(&self) -> Span {
        if self.modes.places_count_from_the_margins {
            self.margins
        } else {
            super::every_row_of(self.size)
        }
    }

    pub(super) fn go_up(&mut self, count: u16) {
        let row = self.cursor.place.row;
        let first = if row >= self.margins.first {
            self.margins.first
        } else {
            0
        };
        self.go_to_row(back_within(row, count, first));
    }

    pub(super) fn go_down(&mut self, count: u16) {
        let row = self.cursor.place.row;
        let last = if row < self.margins.end {
            self.last_row_between_the_margins()
        } else {
            self.size.last_row()
        };
        self.go_to_row(forward_within(row, count, last));
    }

    pub(super) fn go_left(&mut self, count: u16) {
        self.go_to_column(back_within(self.cursor.place.column, count, 0));
    }

    pub(super) fn go_right(&mut self, count: u16) {
        let column = self.cursor.place.column;
        self.go_to_column(forward_within(column, count, self.size.last_column()));
    }

    pub(super) fn go_to_a_later_stop(&mut self, count: u16) {
        let later = Span {
            first: self.cursor.place.column + 1,
            end: self.size.columns,
        };
        if later.first < later.end {
            let stop = self.tab_stops.counted_from_the_left(later, count);
            self.go_to_column(stop.unwrap_or(self.size.last_column()));
        }
    }

    pub(super) fn go_to_an_earlier_stop(&mut self, count: u16) {
        let earlier = Span {
            first: 0,
            end: self.cursor.place.column,
        };
        let stop = self.tab_stops.counted_from_the_right(earlier, count);
        self.go_to_column(stop.unwrap_or(0));
    }

    fn last_row_between_the_margins(&self) -> u16 {
        self.margins.end.saturating_sub(1)
    }

    pub(super) fn step_down(&mut self) {
        let row = self.cursor.place.row;
        if row == self.last_row_between_the_margins() {
            self.scroll_up(1);
            self.go_to_row(row);
        } else {
            self.go_to_row(forward_within(row, 1, self.size.last_row()));
        }
    }

    pub(super) fn step_up(&mut self) {
        let row = self.cursor.place.row;
        if row == self.margins.first {
            self.scroll_down(1);
        } else if let Some(row_above) = row.checked_sub(1) {
            self.go_to_row(row_above);
        }
    }

    pub(super) fn wrap(&mut self, end: End) -> bool {
        let row = self.cursor.place.row;
        let scrolls = row == self.last_row_between_the_margins();
        let moves = scrolls || row < self.size.last_row();
        if moves {
            self.set_the_end_of_the_row(row, end);
        }
        self.step_down();
        self.go_to_column(0);
        if scrolls && let Some(row_above) = row.checked_sub(1) {
            self.set_the_end_of_the_row(row_above, end);
        }
        self.cursor.came_into_the_row_by_the_wrap = moves;
        moves
    }
}
