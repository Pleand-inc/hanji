use std::mem;

use super::{
    Failure, LookNumber, Place, ReadCell, ReadScreen, Row, ScreenInUse, Size, Span, Terminal,
};
use crate::cell::Kind;
use crate::cursor::Stand;
use crate::look::Look;
use hanji_engine_rules::changed_since;

impl Terminal {
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    #[must_use]
    pub fn screen_in_use(&self) -> ScreenInUse {
        self.in_use
    }

    #[must_use]
    pub fn cursor(&self) -> Place {
        self.cursor.place
    }

    #[must_use]
    pub fn is_a_wrap_pending(&self) -> bool {
        self.cursor.stand == Stand::WrapPending
    }

    #[must_use]
    pub fn margins(&self) -> Span {
        self.margins
    }

    #[must_use]
    pub fn row(&self, row: u16) -> Option<&Row> {
        self.screen().grid.row(row)
    }

    pub fn read_the_screen(&self, since: Option<u64>) -> Result<ReadScreen, Failure> {
        let picture = self.picture_to_read();
        let rows = self
            .screen_named(picture.screen)
            .grid
            .rows_to_read(|change| {
                since.is_none_or(|since| changed_since(change, since, picture.number))
            })
            .map_err(Failure::NoMemory)?;
        let numbers_its_rows = match picture.screen {
            ScreenInUse::Main => true,
            ScreenInUse::Alternate => false,
        };
        Ok(ReadScreen {
            number: picture.number,
            size: self.size,
            screen_in_use: picture.screen,
            numbering: picture.numbering,
            number_of_the_oldest_row: numbers_its_rows
                .then(|| self.number_of_the_oldest_row_beside(&picture)),
            number_of_the_first_row: numbers_its_rows.then_some(picture.end_of_the_history),
            cursor: picture.cursor,
            cursor_look: picture.cursor_look,
            input_modes: self.input_modes,
            keyboard_flags: self.keyboard_flags(),
            rows,
        })
    }

    #[must_use]
    pub fn look(&self, number: LookNumber) -> Look {
        self.looks.look(number)
    }

    #[must_use]
    pub fn cell(&self, place: Place) -> Option<ReadCell> {
        let row = self.row(place.row)?;
        let cell = row.cell(place.column)?;
        Some(ReadCell {
            kind: cell.kind(),
            points: row.points_at(place.column),
            look: self.look(cell.look()),
        })
    }

    #[must_use]
    pub fn place_of_the_character_before_the_cursor(&self) -> Option<Place> {
        let Place { row, column } = self.cursor.place;
        let last_cell = match self.cursor.stand {
            Stand::BeforeTheNextCharacter => column.checked_sub(1)?,
            Stand::OnTheCharacterInTheLastColumn | Stand::WrapPending => column,
        };
        let column = match self.row(row)?.cell(last_cell)?.kind() {
            Kind::Empty | Kind::FirstOfTwo => return None,
            Kind::OneCell => last_cell,
            Kind::SecondOfTwo => last_cell.checked_sub(1)?,
        };
        Some(Place { row, column })
    }

    #[must_use]
    pub fn row_of_the_marked_prompt(&self) -> Option<u16> {
        self.main.grid.row_of_the_prompt()
    }

    #[must_use]
    pub fn last_row_of_the_history_goes_on(&self) -> bool {
        self.history.last_row_goes_on()
    }

    #[must_use]
    pub fn lacked_memory(&self) -> bool {
        self.lacked_memory
    }

    pub fn take_the_lack_of_memory(&mut self) -> bool {
        mem::take(&mut self.lacked_memory)
    }
}
