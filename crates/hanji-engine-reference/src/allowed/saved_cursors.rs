use hanji_engine::terminal::{Kind, Place, ScreenInUse, Terminal};

use super::cursors::{
    FIRST_PLACE, cells_behind_the_text, has_a_wrap_pending_on_a_character,
    move_the_cursor_to_that_of,
};
use crate::engine_side::{copy_with_the_cursor_restored, ends_softly};
use crate::failure::Failure;
use crate::moment::Moment;
use crate::reference_side::Reference;
use crate::report::Row;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SavedOnTheAlternateScreen {
    #[default]
    Nowhere,
    InRow(u16),
    InARowThatLeft,
    OnAScreenThatGotAnotherSizeWhileItWasLeft,
}

impl SavedOnTheAlternateScreen {
    #[must_use]
    pub fn after(self, moment: &Moment) -> Self {
        let after = &moment.after;
        if after.screen == ScreenInUse::Main {
            return if moment.step().is_none() && self != Self::Nowhere {
                Self::OnAScreenThatGotAnotherSizeWhileItWasLeft
            } else {
                self
            };
        }
        if moment.saves_the_cursor() && !moment.enters_the_alternate_screen() {
            return Self::InRow(after.cursor.row);
        }
        match self {
            Self::InRow(row) if moment.step().is_none() => {
                let rows = after.size.rows;
                let rows_that_left =
                    (moment.last_row_in_use_before_the_size + 1).saturating_sub(rows);
                row.checked_sub(rows_that_left)
                    .map(|row| row.min(rows - 1))
                    .map_or(Self::InARowThatLeft, Self::InRow)
            }
            Self::Nowhere
            | Self::InRow(_)
            | Self::InARowThatLeft
            | Self::OnAScreenThatGotAnotherSizeWhileItWasLeft => self,
        }
    }

    #[must_use]
    pub fn can_be_in_an_empty_row_that_leaves(self, moment: &Moment) -> bool {
        let lowest_row = match self {
            Self::InRow(row) => row,
            Self::OnAScreenThatGotAnotherSizeWhileItWasLeft => moment.before.size.rows - 1,
            Self::Nowhere | Self::InARowThatLeft => return false,
        };
        moment.step().is_none()
            && moment.after.screen == ScreenInUse::Alternate
            && lowest_row > moment.last_row_in_use_before_the_size
            && lowest_row >= moment.after.size.rows
    }
}

pub fn holds_an_empty_row_of_the_alternate_screen(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let stands_elsewhere = (engine.cursor(), engine.is_a_wrap_pending())
        != (reference.cursor()?, reference.is_a_wrap_pending()?);
    Ok(stands_elsewhere
        && moment
            .saved_on_the_alternate_screen
            .can_be_in_an_empty_row_that_leaves(moment))
}

pub fn restores_the_place_of_an_earlier_use(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    Ok(moment.before.screen == ScreenInUse::Alternate
        && moment.saved_on_the_alternate_screen
            == SavedOnTheAlternateScreen::OnAScreenThatGotAnotherSizeWhileItWasLeft
        && (engine.cursor(), engine.is_a_wrap_pending())
            != (reference.cursor()?, reference.is_a_wrap_pending()?))
}

pub fn keep_the_first_place_of_a_saved_cursor(
    engine: &mut Terminal,
    reference: &mut Reference,
    moment: &mut Moment,
) -> Result<bool, Failure> {
    let there = reference.cursor()?;
    let left = moment.after.screen == ScreenInUse::Alternate
        && moment.saved_on_the_alternate_screen == SavedOnTheAlternateScreen::InARowThatLeft
        && engine.cursor() == FIRST_PLACE
        && there.row == 0
        && there.column > 0;
    if left {
        move_the_cursor_to_that_of(engine, reference, moment);
    }
    Ok(left)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SavedOnTheMainScreen {
    #[default]
    AtTheSamePlace,
    ByTheEngineAloneAt(Place, Row),
    AtAPlaceThatIsNotFollowed(Row),
    OnAScreenThatChangedItsSizeAgainWhileItWasLeft,
}

impl SavedOnTheMainScreen {
    #[must_use]
    pub fn row(self) -> Option<Row> {
        match self {
            Self::AtTheSamePlace | Self::OnAScreenThatChangedItsSizeAgainWhileItWasLeft => None,
            Self::ByTheEngineAloneAt(_, row) | Self::AtAPlaceThatIsNotFollowed(row) => Some(row),
        }
    }

    pub fn after(self, engine: &Terminal, moment: &Moment) -> Result<Self, Failure> {
        if moment.saves_the_cursor() && moment.before.screen == ScreenInUse::Main {
            return Ok(Self::AtTheSamePlace);
        }
        let changed_its_size_again =
            moment.step().is_none() && moment.trail.the_size_changed_under_the_alternate_screen;
        if changed_its_size_again && self == Self::AtTheSamePlace {
            return Ok(Self::OnAScreenThatChangedItsSizeAgainWhileItWasLeft);
        }
        if moment.after.screen == ScreenInUse::Alternate || !moment.shows_a_screen_after_a_size() {
            return Ok(self);
        }
        let restored = copy_with_the_cursor_restored(engine)?;
        let place = restored.cursor();
        let cells = moment
            .cursors_behind_the_text
            .cells_to_the_saved_cursor(moment);
        Ok(if stands_on_a_wrapped_character(&restored) {
            Self::ByTheEngineAloneAt(place, Row::CursorOnAWideCharacterThatIsWrapped)
        } else if cells.is_some() && cells == cells_behind_the_text(&restored) {
            Self::ByTheEngineAloneAt(place, Row::CursorLeftBehindTheText)
        } else {
            self.row().map_or(self, Self::AtAPlaceThatIsNotFollowed)
        })
    }

    #[must_use]
    pub fn after_a_line_was_joined(self, row: Row, moment: &Moment) -> Self {
        let was_moved_with_the_line = moment.changes_the_columns()
            && moment.after.screen == ScreenInUse::Main
            && self == Self::AtTheSamePlace;
        if was_moved_with_the_line {
            Self::AtAPlaceThatIsNotFollowed(row)
        } else {
            self
        }
    }
}

fn stands_on_a_wrapped_character(engine: &Terminal) -> bool {
    let place = engine.cursor();
    let stands_on_a_wide_character = engine
        .cell(place)
        .is_some_and(|cell| cell.kind == Kind::FirstOfTwo);
    let stands_behind_an_empty_cell = end_of_the_row_above(engine)
        .filter(|end| ends_softly(engine, end.row))
        .and_then(|end| engine.cell(end))
        .is_some_and(|cell| cell.kind == Kind::Empty);
    place.column == 0 && stands_on_a_wide_character && stands_behind_an_empty_cell
}

fn end_of_the_row_above(engine: &Terminal) -> Option<Place> {
    engine.cursor().row.checked_sub(1).map(|row| Place {
        row,
        column: engine.size().columns.saturating_sub(1),
    })
}

pub fn keep_the_saved_place_of_the_engine(
    engine: &mut Terminal,
    reference: &mut Reference,
    moment: &mut Moment,
) -> Result<bool, Failure> {
    let SavedOnTheMainScreen::ByTheEngineAloneAt(place, row) = moment.saved_on_the_main_screen
    else {
        return Ok(false);
    };
    let there = reference.cursor()?;
    let is_the_place_of_the_row = if row == Row::CursorOnAWideCharacterThatIsWrapped {
        end_of_the_row_above(engine) == Some(there)
    } else {
        !has_a_wrap_pending_on_a_character(&moment.after)
    };
    let is_restored_elsewhere = moment.after.screen == ScreenInUse::Main
        && engine.cursor() == place
        && there != place
        && is_the_place_of_the_row;
    if is_restored_elsewhere {
        move_the_cursor_to_that_of(engine, reference, moment);
    }
    Ok(is_restored_elsewhere)
}

#[cfg(test)]
mod tests {
    use super::{SavedOnTheAlternateScreen, SavedOnTheMainScreen};
    use crate::moment::{Happening, Moment};
    use crate::report::Row;
    use hanji_engine::terminal::{Place, Size, Terminal};

    fn size_from_five_rows_to_two(last_row_in_use: u16) -> Moment {
        let mut terminal = Terminal::new(Size {
            columns: 2,
            rows: 5,
        })
        .unwrap();
        terminal.take(b"\x1B[?47h");
        let mut moment = Moment::at_the_start_of(&terminal).unwrap();
        moment.after.size.rows = 2;
        moment.last_row_in_use_before_the_size = last_row_in_use;
        moment
    }

    fn change_of_the_columns(output: &[u8]) -> Moment {
        let size = Size {
            columns: 2,
            rows: 5,
        };
        let mut terminal = Terminal::new(size).unwrap();
        terminal.take(output);
        let mut moment = Moment::at_the_start_of(&terminal).unwrap();
        moment.after.size.columns = 3;
        moment.happening = Happening::Size(moment.after.size);
        moment
    }

    #[test]
    fn a_saved_cursor_of_the_main_screen_is_not_followed_after_its_line_was_joined() {
        let row = Row::RowWithoutItsContinuation;
        let at_the_same_place = SavedOnTheMainScreen::AtTheSamePlace;
        let on_the_main_screen = change_of_the_columns(b"");
        let on_the_alternate_screen = change_of_the_columns(b"\x1B[?47h");
        let mut of_the_rows_alone = change_of_the_columns(b"");
        of_the_rows_alone.before.size.columns = 3;
        assert_eq!(
            at_the_same_place.after_a_line_was_joined(row, &on_the_main_screen),
            SavedOnTheMainScreen::AtAPlaceThatIsNotFollowed(row)
        );
        for moment in [on_the_alternate_screen, of_the_rows_alone] {
            assert_eq!(
                at_the_same_place.after_a_line_was_joined(row, &moment),
                at_the_same_place
            );
        }
    }

    #[test]
    fn a_saved_cursor_that_the_comparison_follows_stays_followed_after_a_line_was_joined() {
        let place = Place { row: 1, column: 1 };
        let followed =
            SavedOnTheMainScreen::ByTheEngineAloneAt(place, Row::CursorLeftBehindTheText);
        let moment = change_of_the_columns(b"");
        assert_eq!(
            followed.after_a_line_was_joined(Row::RowWithoutItsContinuation, &moment),
            followed
        );
    }

    #[test]
    fn a_saved_cursor_goes_up_with_its_row_and_no_lower_than_the_last_one() {
        let first_row_in_use = size_from_five_rows_to_two(0);
        let first_four = size_from_five_rows_to_two(3);
        assert_eq!(
            SavedOnTheAlternateScreen::InRow(4).after(&first_row_in_use),
            SavedOnTheAlternateScreen::InRow(1)
        );
        assert_eq!(
            SavedOnTheAlternateScreen::InRow(2).after(&first_four),
            SavedOnTheAlternateScreen::InRow(0)
        );
        assert_eq!(
            SavedOnTheAlternateScreen::InRow(1).after(&first_four),
            SavedOnTheAlternateScreen::InARowThatLeft
        );
    }

    #[test]
    fn a_saved_cursor_holds_an_empty_row_that_leaves_and_no_other() {
        let first_row_in_use = size_from_five_rows_to_two(0);
        let every_row_in_use = size_from_five_rows_to_two(4);
        let in_the_last_row = SavedOnTheAlternateScreen::InRow(4);
        let in_a_row_that_stays = SavedOnTheAlternateScreen::InRow(1);
        assert!(in_the_last_row.can_be_in_an_empty_row_that_leaves(&first_row_in_use));
        assert!(!in_the_last_row.can_be_in_an_empty_row_that_leaves(&every_row_in_use));
        assert!(!in_a_row_that_stays.can_be_in_an_empty_row_that_leaves(&first_row_in_use));
    }
}
