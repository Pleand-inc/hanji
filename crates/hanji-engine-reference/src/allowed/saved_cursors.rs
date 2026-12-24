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
                let rows_that_left = moment.before.cursor.row.saturating_sub(after.cursor.row);
                row.checked_sub(rows_that_left)
                    .map_or(Self::InARowThatLeft, Self::InRow)
            }
            Self::Nowhere
            | Self::InRow(_)
            | Self::InARowThatLeft
            | Self::OnAScreenThatGotAnotherSizeWhileItWasLeft => self,
        }
    }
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
