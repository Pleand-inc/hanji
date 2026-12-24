use std::collections::BTreeMap;

use hanji_engine::terminal::{Failure, Row};
use hanji_protocol::fault::NotWritten;
use hanji_protocol::parts::those_that_fit;
use hanji_protocol::screen::{ChangedRow, Screen, ScreenInUse};

use super::engine::Engine;
use super::limits::MOST_BYTES_MADE_AT_ONCE;
use super::translating::screen_in_use;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RestOfAScreen {
    pub heading: Screen,
    pub places: Vec<u16>,
}

pub fn begun(
    mut owed: RestOfAScreen,
    rows: impl IntoIterator<Item = ChangedRow>,
) -> Result<(Screen, Option<RestOfAScreen>), NotWritten> {
    let rows = those_that_fit(rows, MOST_BYTES_MADE_AT_ONCE)?;
    let places = owed.places.split_off(rows.len().min(owed.places.len()));
    let begun = Screen {
        rows,
        more_follows: !places.is_empty(),
        ..owed.heading.clone()
    };
    let rest = begun.more_follows.then_some(RestOfAScreen {
        heading: owed.heading,
        places,
    });
    Ok((begun, rest))
}

fn numbers_of_the_first_rows(before: ScreenInUse, present: ScreenInUse) -> Option<(u64, u64)> {
    match (before, present) {
        (
            ScreenInUse::Main {
                number_of_the_first_row: before,
                ..
            },
            ScreenInUse::Main {
                number_of_the_first_row: present,
                ..
            },
        ) => Some((before, present)),
        (ScreenInUse::Alternate, ScreenInUse::Alternate) => Some((0, 0)),
        (ScreenInUse::Main { .. }, ScreenInUse::Alternate)
        | (ScreenInUse::Alternate, ScreenInUse::Main { .. }) => None,
    }
}

pub fn rows_as_they_are_now<E: Engine>(
    engine: &E,
    rest: &RestOfAScreen,
) -> Result<Option<Vec<(u16, Row)>>, Failure> {
    let present = engine.read_the_screen(None)?;
    let first_rows = numbers_of_the_first_rows(rest.heading.in_use, screen_in_use(&present))
        .filter(|_| rest.heading.numbering.0 == present.numbering.0);
    let Some((before, first)) = first_rows else {
        return Ok(None);
    };
    let mut known = BTreeMap::new();
    if before < first {
        let end = before.saturating_add(u64::from(rest.heading.size.rows));
        let left = engine.read_the_history(present.numbering, &(before..end))?;
        known.extend((left.number_of_the_first_row..).zip(left.rows));
    }
    known.extend(
        present
            .rows
            .into_iter()
            .map(|read| (first.saturating_add(u64::from(read.place)), read.row)),
    );
    Ok(rest
        .places
        .iter()
        .map(|place| {
            known
                .remove(&before.saturating_add(u64::from(*place)))
                .map(|row| (*place, row))
        })
        .collect())
}
