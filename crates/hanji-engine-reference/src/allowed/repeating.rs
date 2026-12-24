use hanji_engine::terminal::Kind;
use hanji_engine::unicode::joins;

use super::Given;
use super::wrapping::room_in_the_row_it_goes_on_in;
use crate::moment::{Moment, Writer};
use crate::rewriting::NEXT_CHARACTER_IN_THE_SET_OF_LETTERS;
use crate::stand_ins::Character;

#[derive(Debug)]
struct Repeated {
    text: String,
    is_inserted_into_a_next_row: bool,
}

pub fn repeat_of_the_character_of_the_program(moment: &mut Moment) -> Option<Given> {
    let writer = moment.trail.last_writer_to_the_reference;
    repeated_when(moment, |_, _| writer == Writer::Comparison)
}

pub fn repeat_of_a_joined_character(moment: &mut Moment) -> Option<Given> {
    repeated_when(moment, |last, _| last.text.chars().count() > 1)
}

pub fn repeat_of_a_character_that_joins_itself(moment: &mut Moment) -> Option<Given> {
    let are_joined = moment.trail.printing.joins_into_clusters;
    repeated_when(moment, |last, _| {
        let mut shown = last.text.chars();
        let first = shown.next();
        are_joined
            && shown.next().is_none()
            && first.is_some_and(|character| joins(&[character], character))
    })
}

pub fn repeat_after_a_change_of_the_character_set(moment: &mut Moment) -> Option<Given> {
    let in_force = moment.last_letter_in_the_set_in_force;
    repeated_when(moment, |last, _| {
        let mut shown = last.text.chars();
        let first = shown.next();
        shown.next().is_none() && in_force.is_some() && in_force != first
    })
}

pub fn repeat_that_is_inserted_into_a_next_row(moment: &mut Moment) -> Option<Given> {
    repeated_when(moment, |_, repeated| repeated.is_inserted_into_a_next_row)
}

fn repeated_when(
    moment: &mut Moment,
    is_shown_otherwise: impl Fn(&Character, &Repeated) -> bool,
) -> Option<Given> {
    let count = moment.number_of_the_plain_sequence(b'b')?;
    let last = moment.trail.last_character.clone()?;
    let repeated = repeated_as_it_was_shown(moment, &last, count);
    is_shown_otherwise(&last, &repeated).then(|| Given::instead(repeated.text))
}

fn repeated_as_it_was_shown(moment: &mut Moment, last: &Character, count: u16) -> Repeated {
    let stand_in = moment.stand_ins.stand_in_for(last);
    let columns = moment.before.size.columns;
    let cells = if last.kind == Kind::FirstOfTwo { 2 } else { 1 };
    let printing = moment.trail.printing;
    let mut place = moment.before.cursor;
    let mut is_a_wrap_pending = moment.before.is_a_wrap_pending;
    let mut repeated = Repeated {
        text: String::new(),
        is_inserted_into_a_next_row: false,
    };
    for _ in 0..count.clamp(1, columns) {
        let lacks_room = place.column + cells > columns;
        if printing.wraps && (is_a_wrap_pending || lacks_room) {
            if printing.inserts
                && !is_a_wrap_pending
                && let Some(room) = room_in_the_row_it_goes_on_in(&moment.before, place)
            {
                repeated.text.push_str(&room);
                repeated.is_inserted_into_a_next_row = true;
            }
            place.row = moment.before.row_after_a_line_feed(place.row);
            place.column = 0;
        }
        repeated.text.push_str(NEXT_CHARACTER_IN_THE_SET_OF_LETTERS);
        repeated.text.push_str(&stand_in);
        let end = place.column + cells;
        is_a_wrap_pending = printing.wraps && end >= columns;
        place.column = end.min(columns.saturating_sub(1));
    }
    repeated
}
