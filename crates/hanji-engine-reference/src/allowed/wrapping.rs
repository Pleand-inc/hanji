use hanji_engine::terminal::{Kind, Place};

use super::Given;
use super::joining::grows_in_the_reference_too;
use crate::moment::{EndOfARow, Moment, Standing, Writer};
use crate::rewriting::{
    to_the_place, wrap_made_pending_again, wrap_pending_on_an_empty_cell, write_again,
};

pub fn stop_to_the_left_at_a_pending_wrap(moment: &Moment) -> Option<Given> {
    moment.number_of_the_plain_sequence(b'Z')?;
    moment
        .before
        .is_a_wrap_pending
        .then(|| Given::after(to_the_column_of_the_cursor(moment)))
}

pub fn wrap_from_before_the_wrapping_was_on(moment: &Moment) -> Option<Given> {
    let can_be_shown_from_now_on = moment.step().is_some()
        && (moment.wraps_after_it()
            || moment.saves_the_cursor()
            || moment.before.screen != moment.after.screen);
    (moment.the_reference_hides_a_wrap && can_be_shown_from_now_on)
        .then(|| Given::before(&format!("\x1B[{}G", moment.before.cursor.column + 1)))
}

fn to_the_column_of_the_cursor(moment: &Moment) -> String {
    format!("\x1B[{}G", moment.after.cursor.column + 1)
}

pub fn narrower_character_behind_a_gap(moment: &mut Moment) -> Option<Given> {
    let before = moment.before;
    let stands_behind_a_gap = before.is_a_wrap_pending
        && before.end_of_its_row == EndOfARow::GoesOnBehindAGap
        && moment.trail.last_writer_to_the_reference == Writer::Comparison;
    let shows_a_narrower_character = moment.shows_a_character()
        && moment
            .after
            .before_the_cursor
            .is_some_and(|cell| cell.kind == Kind::OneCell);
    (stands_behind_a_gap && shows_a_narrower_character).then(|| {
        let without_the_wrap = format!("\x1B[{}G", before.cursor.column + 1);
        let pending = wrap_pending_on_an_empty_cell(moment, &before);
        Given::before(&[without_the_wrap, pending].concat())
    })
}

pub fn insertion_of_a_wide_character(moment: &mut Moment) -> Option<Given> {
    moment.step()?.last_character()?;
    let before = moment.before;
    let after = moment.after;
    if !moment.trail.printing.inserts || !after.wide_character_before_the_cursor() {
        return None;
    }
    let grew = after
        .before_the_cursor
        .is_some_and(|cell| cell.points.as_slice().len() > 1);
    if grew && after.place_before_the_cursor == before.place_before_the_cursor {
        return grows_in_the_reference_too(moment).then(|| Given::before("\x1B[@"));
    }
    let goes_on_for_its_width = moment.trail.printing.wraps
        && before.is_in_the_last_column()
        && before.is_a_wrap_pending == grew;
    if !goes_on_for_its_width {
        return None;
    }
    let room = room_in_the_row_it_goes_on_in(&before, before.cursor)?;
    if grew && before.wraps_into_its_own_row(before.cursor.row) {
        let written = write_again(moment, &after.before_the_cursor?);
        let look_in_use = &moment.look_in_use;
        return Some(Given::instead(format!(
            "{room}{written}\x1B[{look_in_use}m"
        )));
    }
    let pending = wrap_made_pending_again(moment, &before);
    Some(Given::before(&[room, pending].concat()))
}

pub fn room_in_the_row_it_goes_on_in(standing: &Standing, place: Place) -> Option<String> {
    if standing.wraps_into_its_own_row(place.row) {
        Some("\r".to_owned())
    } else {
        room_in_the_next_row(standing, place)
    }
}

fn room_in_the_next_row(standing: &Standing, place: Place) -> Option<String> {
    let row = standing.row_after_a_line_feed(place.row);
    let back = if row == standing.margins.first {
        to_the_place(place)
    } else {
        format!("\x1B[A\x1B[{}G", standing.size.columns)
    };
    (row != place.row).then(|| format!("\x1B[B\r\x1B[2@{back}"))
}
