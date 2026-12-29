mod cursors;
mod empty_cells;
mod gaps;
mod joining;
mod repeating;
mod row_ends;
mod saved_cursors;
mod sequences;
mod wrapping;

use hanji_engine::terminal::{
    KeyForm, Kind, MouseForm, MouseReports, Place, ReadCell, ScreenInUse, Terminal,
};
use hanji_engine::unicode::joins;

use crate::engine_side::{ends_softly, inserts, places_count_from_the_margins};
use crate::failure::Failure;
use crate::moment::{Moment, UseOfTheAlternateScreen, Writer, has_a_stop_from_the_start};
use crate::reference_side::Reference;
use crate::report::Row;
use crate::rewriting::{
    NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, empty_cell_behind_a_character, has_only_a_background,
    look_as_a_sequence, to_the_place, wrap_made_pending_again, write_again,
};
use crate::stand_ins::Character;
use crate::steps::Act;
pub use cursors::{
    CursorsBehindTheText, FIRST_PLACE, Leaving, MainScreenUnderTheAlternate, SAVING_OF_THE_CURSOR,
    keep_the_cell_of_the_cursor_left_behind,
};
pub use empty_cells::drop_the_looks_of_empty_cells_of_no_line;
pub use gaps::{
    RowBeforeAWideCharacter, gap_that_a_deletion_moved, gaps_at_a_change_of_the_size,
    gaps_whose_row_ended, loses_the_look_of_a_gap_in_an_erasure, rows_before_a_wide_character,
};
use joining::{THREE_EM_DASH, given_by_the_joining};
pub use joining::{
    gets_wider_after_a_change_of_the_look, joined_by_the_reference, joins_a_character_of_16_points,
};
pub use repeating::repeat_of_the_character_of_the_program;
pub use row_ends::row_that_goes_on_after_an_erasure;
pub use saved_cursors::{
    SavedOnTheAlternateScreen, SavedOnTheMainScreen, holds_an_empty_row_of_the_alternate_screen,
    keep_the_first_place_of_a_saved_cursor, keep_the_saved_place_of_the_engine,
    restores_the_place_of_an_earlier_use,
};

const NOTHING: &str = "\x18";
const MOST_POINTS_OF_THE_ENGINE: usize = 16;
const FIRST_CONTROL_OF_EIGHT_BITS: u8 = 0x80;
const LAST_CONTROL_OF_EIGHT_BITS: u8 = 0x9F;
const DROPPED_BYTES: [u8; 2] = [0x00, 0x7F];
const MODES_THAT_SWITCH_THE_SCREEN: [u16; 3] = [47, 1047, 1049];
const EMPTY_KEYBOARD_STACK: &str = "\x1B[<8u";

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Given {
    pub before: String,
    pub instead: Option<Vec<u8>>,
    pub after: String,
}

impl Given {
    fn instead(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            instead: Some(bytes.into()),
            ..Self::default()
        }
    }

    fn before(text: &str) -> Self {
        Self {
            before: text.to_owned(),
            ..Self::default()
        }
    }

    fn after(text: String) -> Self {
        Self {
            after: text,
            ..Self::default()
        }
    }
}

pub fn given_by(row: Row, moment: &mut Moment) -> Option<Given> {
    match row {
        Row::DroppedByte => dropped_byte(moment),
        Row::CountOfZero => sequences::count_of_zero(moment),
        Row::StepsDownPastTheMargin => sequences::steps_down_past_the_margin(moment),
        Row::SwitchBackAtAPendingWrap => sequences::switch_back_at_a_pending_wrap(moment),
        Row::StopToTheLeftAtAPendingWrap => wrapping::stop_to_the_left_at_a_pending_wrap(moment),
        Row::WrapFromBeforeTheWrappingWasOn => {
            wrapping::wrap_from_before_the_wrapping_was_on(moment)
        }
        Row::InsertionOfAWideCharacter => wrapping::insertion_of_a_wide_character(moment)
            .or_else(|| repeating::repeat_that_is_inserted_into_a_next_row(moment)),
        Row::GapBeforeANarrowerCharacter => wrapping::narrower_character_behind_a_gap(moment)
            .or_else(|| given_by_the_joining(row, moment)),
        Row::WidthOfALaterCodePoint
        | Row::BackgroundOfAnEmptyCell
        | Row::CodePointsThatUnicodeJoins
        | Row::CodePointThatJoinsNothing
        | Row::CharacterThatACodePointJoins
        | Row::SelectorBehindNoPictograph
        | Row::CharacterThatGetsWiderAfterAChangeOfTheLook
        | Row::CodePointThatJoinsNothingWithoutClusters => given_by_the_joining(row, moment),
        Row::RepeatOfAJoinedCharacter => repeating::repeat_of_a_joined_character(moment),
        Row::RepeatOfACharacterThatJoinsItself => {
            repeating::repeat_of_a_character_that_joins_itself(moment)
        }
        Row::RepeatAfterAChangeOfTheCharacterSet => {
            repeating::repeat_after_a_change_of_the_character_set(moment)
        }
        Row::OneReportOfTheMouseAfterAnother => {
            sequences::one_report_of_the_mouse_after_another(moment)
        }
        Row::ErasureAtAPendingWrap => erasure_at_a_pending_wrap(moment),
        Row::StringCutOff => string_that_is_cut_off(moment),
        Row::ByteInsideASequence => byte_from_80_on_inside_a_sequence(moment),
        Row::EarlierContentOfTheAlternateScreen => earlier_content_of_the_alternate_screen(moment),
        Row::EarlierKeyboardOfTheAlternateScreen => {
            earlier_keyboard_of_the_alternate_screen(moment)
        }
        Row::RowWithoutItsContinuation
        | Row::PromptAtAChangeOfTheSize
        | Row::CursorOnAWideCharacterThatIsWrapped
        | Row::RowsAfterAChangeOfTheSize
        | Row::SavedCursorBelowTheText
        | Row::ColumnOfACursorWhoseRowLeft
        | Row::CursorRestoredOutsideTheMargins
        | Row::TabStopsAfterAChangeOfTheColumns
        | Row::ErasureInsideARowThatGoesOn
        | Row::LookOfAGapAtAChangeOfTheSize
        | Row::LookOfAGapWhoseRowEnds
        | Row::CursorLeftBehindTheText
        | Row::SavedCursorOfTheAlternateScreen
        | Row::LookOfAnEmptyCellOfNoLine => None,
        Row::StepUpAtAPendingWrap => sequences::step_up_at_a_pending_wrap(moment),
        Row::BlankOfLineDrawing => blank_of_line_drawing(moment),
        Row::ErasureAtAMarkedPrompt => erasure_at_a_marked_prompt(moment),
        Row::CharacterOfManyPoints => character_of_more_than_16_points(moment),
        Row::RepeatAboveTheColumns => repeat_above_the_columns(moment),
        Row::ChangeOfTheColumnsWithoutWrapping => change_of_the_columns_without_wrapping(moment),
        Row::ThreeEmDash => three_em_dash(moment),
        Row::EndOfACommand => end_of_a_command(moment),
    }
}

pub fn keep_a_restored_cursor_between_the_margins(
    engine: &mut Terminal,
    reference: &mut Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let margins = moment.after.margins;
    let is_restored_outside = moment.restores_the_cursor()
        && !margins.holds(reference.cursor()?.row)
        && places_count_from_the_margins(engine);
    if is_restored_outside {
        let place = counted_from(margins.first, moment.after.cursor);
        reference.take(to_the_place(place).as_bytes());
    }
    Ok(is_restored_outside)
}

fn dropped_byte(moment: &Moment) -> Option<Given> {
    let step = moment.step()?;
    let is_text = step.acts.iter().all(|act| matches!(act, Act::Character(_)));
    (is_text && step.bytes.iter().any(|byte| DROPPED_BYTES.contains(byte))).then(|| {
        let mut bytes = step.bytes.clone();
        bytes.retain(|byte| !DROPPED_BYTES.contains(byte));
        Given::instead(bytes)
    })
}

fn erasure_at_a_pending_wrap(moment: &mut Moment) -> Option<Given> {
    let before = moment.before;
    if !before.is_a_wrap_pending {
        return None;
    }
    let is_in_the_last_row = before.cursor.row + 1 == before.size.rows;
    if moment.number_of_the_plain_sequence(b'K') == Some(0) {
        return Some(Given::instead(NOTHING));
    }
    if moment.number_of_the_plain_sequence(b'J') != Some(0) {
        return None;
    }
    Some(if is_in_the_last_row {
        Given::instead(NOTHING)
    } else {
        Given::after(wrap_made_pending_again(moment, &before))
    })
}

fn string_that_is_cut_off(moment: &Moment) -> Option<Given> {
    let step = moment.step()?;
    let is_cut_off_by_another_sequence =
        step.acts.contains(&Act::StringCutOff) && !step.ends_in_text;
    is_cut_off_by_another_sequence.then(|| Given::instead(NOTHING))
}

fn byte_from_80_on_inside_a_sequence(moment: &Moment) -> Option<Given> {
    let step = moment.step()?;
    match step.acts.last()? {
        Act::SequenceCutOffByAByte => Some(Given::after(NOTHING.to_owned())),
        Act::Dcs(_) | Act::IgnoredString => step
            .bytes
            .iter()
            .any(|byte| is_a_control_of_eight_bits(*byte))
            .then(|| Given::instead(without_bytes_from_80_on(&step.bytes))),
        Act::Character(_)
        | Act::Control(_)
        | Act::Escape(_, _)
        | Act::ControlSequence(_, _)
        | Act::Osc(_)
        | Act::StringCutOff => None,
    }
}

fn is_a_control_of_eight_bits(byte: u8) -> bool {
    (FIRST_CONTROL_OF_EIGHT_BITS..=LAST_CONTROL_OF_EIGHT_BITS).contains(&byte)
}

fn without_bytes_from_80_on(bytes: &[u8]) -> Vec<u8> {
    bytes
        .iter()
        .map(|byte| if byte.is_ascii() { *byte } else { b'_' })
        .collect()
}

fn earlier_content_of_the_alternate_screen(moment: &mut Moment) -> Option<Given> {
    let (sequence, last) = moment.sequence()?;
    let is_a_switch = sequence.mark() == Some(b'?')
        && sequence.intermediates().is_empty()
        && (last == b'h' || last == b'l');
    if !is_a_switch {
        return None;
    }
    let target = if last == b'h' {
        ScreenInUse::Alternate
    } else {
        ScreenInUse::Main
    };
    let mut screen = moment.before.screen;
    let mut kept = Vec::new();
    for mode in sequence.parameters().iter().map(|mode| mode.value) {
        let switches = MODES_THAT_SWITCH_THE_SCREEN.contains(&mode);
        if !switches || screen != target {
            kept.push(mode.to_string());
        }
        if switches {
            screen = target;
        }
    }
    let shows_earlier_content = moment.enters_the_alternate_screen()
        && moment.trail.last_use_of_the_alternate_screen != UseOfTheAlternateScreen::None;
    let instead = (kept.len() < sequence.parameters().len()).then(|| {
        if kept.is_empty() {
            NOTHING.into()
        } else {
            format!("\x1B[?{}{}", kept.join(";"), char::from(last)).into_bytes()
        }
    });
    (instead.is_some() || shows_earlier_content).then(|| Given {
        instead,
        after: if shows_earlier_content {
            erasure_that_keeps_a_pending_wrap(moment)
        } else {
            String::new()
        },
        ..Given::default()
    })
}

fn erasure_that_keeps_a_pending_wrap(moment: &mut Moment) -> String {
    let after = moment.after;
    let (erasure, pending) = if after.margins_hold_every_row() {
        (format!("\x1B[{}S", after.size.rows), String::new())
    } else {
        (
            "\x1B[2J".to_owned(),
            wrap_made_pending_again(moment, &after),
        )
    };
    format!("\x1B[m{erasure}\x1B[{}m{pending}", moment.look_in_use)
}

fn earlier_keyboard_of_the_alternate_screen(moment: &Moment) -> Option<Given> {
    let was_used = moment.trail.last_use_of_the_alternate_screen != UseOfTheAlternateScreen::None;
    (moment.enters_the_alternate_screen() && was_used)
        .then(|| Given::after(EMPTY_KEYBOARD_STACK.to_owned()))
}

fn blank_of_line_drawing(moment: &Moment) -> Option<Given> {
    let is_a_low_line = moment.step()?.last_character() == Some('_');
    let is_shown_as_a_blank = moment
        .after
        .before_the_cursor
        .is_some_and(|cell| cell.points.as_slice() == [' ']);
    (is_a_low_line && is_shown_as_a_blank).then(|| Given::instead(" "))
}

fn erasure_at_a_marked_prompt(moment: &Moment) -> Option<Given> {
    let is_the_erasure = moment.number_of_the_plain_sequence(b'J') == Some(2);
    let can_be_at_a_prompt =
        moment.trail.a_prompt_was_marked && moment.before.screen == ScreenInUse::Main;
    (is_the_erasure && can_be_at_a_prompt).then(|| Given::instead("\x1B[1J\x1B[J"))
}

fn character_of_more_than_16_points(moment: &Moment) -> Option<Given> {
    let is_dropped = moment.joins_a_character_of_16_points
        && moment.after.before_the_cursor == moment.before.before_the_cursor;
    is_dropped.then(|| Given::instead(NOTHING))
}

fn repeat_above_the_columns(moment: &Moment) -> Option<Given> {
    let columns = moment.before.size.columns;
    moment
        .number_of_the_plain_sequence(b'b')
        .filter(|count| *count > columns)
        .map(|_| Given::instead(format!("\x1B[{columns}b")))
}

pub fn keep_the_tab_stops(reference: &mut Reference, moment: &mut Moment) -> Result<bool, Failure> {
    let Some(stops) = tab_stops_after_a_change_of_the_columns(moment) else {
        return Ok(false);
    };
    let there = reference.screen()?;
    let after = moment.after;
    let pending = if there.is_a_wrap_pending {
        wrap_made_pending_again(moment, &after)
    } else {
        String::new()
    };
    let column = there.cursor.column + 1;
    reference.take(format!("{stops}\x1B[{column}G{pending}").as_bytes());
    Ok(true)
}

fn tab_stops_after_a_change_of_the_columns(moment: &Moment) -> Option<String> {
    if !moment.changes_the_columns() {
        return None;
    }
    let stops = moment.trail.stops_after(
        usize::from(moment.before.size.columns),
        usize::from(moment.after.size.columns),
    );
    let are_those_from_the_start = stops
        .iter()
        .enumerate()
        .all(|(column, stands)| *stands == has_a_stop_from_the_start(column));
    if are_those_from_the_start {
        return None;
    }
    let set_again = stops
        .iter()
        .enumerate()
        .filter(|(_, stands)| **stands)
        .map(|(column, _)| format!("\x1B[{}G\x1BH", column + 1))
        .collect::<Vec<_>>()
        .concat();
    Some(format!("\x1B[3g{set_again}"))
}

fn change_of_the_columns_without_wrapping(moment: &Moment) -> Option<Given> {
    (moment.changes_the_columns() && !moment.trail.printing.wraps).then(|| Given {
        before: format!("\x1B[?7h\x1B[{}G", moment.before.cursor.column + 1),
        after: "\x1B[?7l".to_owned(),
        ..Given::default()
    })
}

fn three_em_dash(moment: &mut Moment) -> Option<Given> {
    let is_joined = moment
        .after
        .before_the_cursor
        .is_some_and(|cell| cell.points.as_slice().len() > 1);
    if moment.step()?.last_character() != Some(THREE_EM_DASH) || is_joined {
        return None;
    }
    Some(Given::instead(moment.stand_ins.stand_in_for(&Character {
        text: THREE_EM_DASH.to_string(),
        kind: Kind::OneCell,
    })))
}

fn end_of_a_command(moment: &Moment) -> Option<Given> {
    moment
        .ends_a_command()
        .then(|| Given::after([modes_after(moment), keyboard_after(moment)].concat()))
}

fn modes_after(moment: &Moment) -> String {
    let modes = moment.after.input_modes;
    [
        (1, modes.cursor_keys == KeyForm::Application),
        (66, modes.keypad == KeyForm::Application),
        (1000, modes.mouse == MouseReports::Presses),
        (1002, modes.mouse == MouseReports::PressesAndDrags),
        (1003, modes.mouse == MouseReports::AllMotion),
        (1004, modes.focus_is_reported),
        (1006, modes.mouse_form == MouseForm::Sgr),
        (1007, modes.wheel_sends_cursor_keys),
        (2004, modes.paste_is_marked),
        (2026, false),
        (25, moment.after.cursor_is_shown),
    ]
    .map(|(mode, is_set)| format!("\x1B[?{mode}{}", if is_set { 'h' } else { 'l' }))
    .concat()
}

fn keyboard_after(moment: &Moment) -> String {
    if moment.after.screen == ScreenInUse::Alternate {
        return String::new();
    }
    let entries = moment
        .trail
        .keyboard_at_the_command
        .iter()
        .flatten()
        .map(|flags| format!("\x1B[>{flags}u"))
        .collect::<Vec<_>>()
        .concat();
    format!("{EMPTY_KEYBOARD_STACK}{entries}")
}

pub fn rows_without_their_continuation(
    engine: &mut Terminal,
    reference: &Reference,
    moment: &mut Moment,
) -> Result<Option<String>, Failure> {
    let rows = rows_that_end(engine, |row| reference.row_goes_on(row))?;
    Ok(ends_written_again(engine, moment, rows))
}

pub fn rows_that_end_with_a_background(
    engine: &mut Terminal,
    reference: &Reference,
    moment: &mut Moment,
) -> Result<Option<String>, Failure> {
    let rows = rows_that_end(engine, |row| {
        reference.ends_with_the_background_of_a_look(row)
    })?;
    Ok(ends_written_again(engine, moment, rows))
}

fn rows_that_end(
    engine: &Terminal,
    is_shown_otherwise: impl Fn(u16) -> Result<bool, Failure>,
) -> Result<Vec<u16>, Failure> {
    let mut rows = Vec::new();
    if engine.screen_in_use() == ScreenInUse::Main {
        for row in 0..engine.size().rows {
            if !ends_softly(engine, row) && is_shown_otherwise(row)? {
                rows.push(row);
            }
        }
    }
    Ok(rows)
}

fn ends_written_again(
    engine: &mut Terminal,
    moment: &mut Moment,
    rows: Vec<u16>,
) -> Option<String> {
    if rows.is_empty() {
        return None;
    }
    let written = rows
        .into_iter()
        .filter_map(|row| last_cell_written_again(engine, moment, row))
        .collect::<String>();
    let after = moment.after;
    let wrap = wrap_made_pending_again(moment, &after);
    let cursor = engine.cursor();
    Some(rewriting_beside_the_cursor(
        engine,
        moment,
        Rewriting {
            written,
            cursor,
            wrap,
        },
    ))
}

#[derive(Debug)]
struct Rewriting {
    written: String,
    cursor: Place,
    wrap: String,
}

fn rewriting_beside_the_cursor(
    engine: &mut Terminal,
    moment: &Moment,
    rewriting: Rewriting,
) -> String {
    let Rewriting {
        written,
        cursor,
        wrap,
    } = rewriting;
    let counts_from_the_margins = places_count_from_the_margins(engine);
    let first_row = if counts_from_the_margins {
        engine.margins().first
    } else {
        0
    };
    let back = to_the_place(counted_from(first_row, cursor));
    let look_in_use = &moment.look_in_use;
    let (off, on) = if counts_from_the_margins {
        ("\x1B[?6l", "\x1B[?6h")
    } else {
        ("", "")
    };
    let (overwriting, inserting) = if inserts(engine) {
        ("\x1B[4l", "\x1B[4h")
    } else {
        ("", "")
    };
    format!("{overwriting}{off}{written}{on}{back}\x1B[{look_in_use}m{wrap}{inserting}")
}

fn counted_from(first_row: u16, place: Place) -> Place {
    Place {
        row: place.row.saturating_sub(first_row),
        column: place.column,
    }
}

fn last_cell_written_again(engine: &Terminal, moment: &mut Moment, row: u16) -> Option<String> {
    let last_column = engine.size().columns.saturating_sub(1);
    let (place, cell) = character_at(
        engine,
        Place {
            row,
            column: last_column,
        },
    )?;
    let erased = [
        to_the_place(place),
        look_as_a_sequence(cell.look),
        "\x1B[K".to_owned(),
    ]
    .concat();
    if cell.kind != Kind::Empty || has_only_a_background(cell.look) {
        return Some([erased, written_in_its_line(engine, moment, (place, cell))].concat());
    }
    let mut written = erased;
    let mut present = (place, cell);
    while let (place, cell) = present
        && cell.kind == Kind::Empty
        && !has_only_a_background(cell.look)
    {
        let Some(column) = place.column.checked_sub(1) else {
            let empty = moment.stand_ins.stand_in_for(&Character::of(&cell));
            written.push_str(&to_the_place(place));
            written.push_str(&look_as_a_sequence(cell.look));
            written.push_str(NEXT_CHARACTER_IN_THE_SET_OF_LETTERS);
            written.push_str(&empty);
            return Some(written);
        };
        let beside_it = Place { row, column };
        written.push_str(&to_the_place(beside_it));
        written.push_str(&empty_cell_behind_a_character(moment, cell.look));
        present = (beside_it, engine.cell(beside_it)?);
    }
    let beside_them = character_at(engine, present.0)?;
    written.push_str(&written_in_its_line(engine, moment, beside_them));
    if beside_them.1.kind == Kind::Empty {
        written.push_str("\x1B[X");
    }
    Some(written)
}

fn written_in_its_line(
    engine: &Terminal,
    moment: &mut Moment,
    (place, cell): (Place, ReadCell),
) -> String {
    let loses_its_later_code_points =
        !moment.trail.printing.wraps && cell.points.as_slice().len() > 1;
    let gap = gap_before(engine, place, &cell);
    let written = if loses_its_later_code_points
        || joins_the_character_before(engine, gap.unwrap_or(place), &cell)
    {
        let stand_in = moment.stand_ins.stand_in_for(&Character::of(&cell));
        moment.trail.last_writer_to_the_reference = Writer::Comparison;
        let look = look_as_a_sequence(cell.look);
        [&look, NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, &stand_in].concat()
    } else {
        write_again(moment, &cell)
    };
    let Some(end_of_the_row_above) = gap else {
        return [to_the_place(place), written].concat();
    };
    let wrapping = if moment.trail.printing.wraps {
        'h'
    } else {
        'l'
    };
    [
        "\x1B[?7h",
        &to_the_place(end_of_the_row_above),
        &written,
        &format!("\x1B[?7{wrapping}"),
    ]
    .concat()
}

fn joins_the_character_before(engine: &Terminal, place: Place, cell: &ReadCell) -> bool {
    let before = place.column.checked_sub(1).and_then(|column| {
        character_at(
            engine,
            Place {
                row: place.row,
                column,
            },
        )
    });
    before.is_some_and(|(_, before)| {
        cell.points
            .as_slice()
            .first()
            .is_some_and(|first| joins(before.points.as_slice(), *first))
    })
}

fn gap_before(engine: &Terminal, place: Place, cell: &ReadCell) -> Option<Place> {
    let row = place.row.checked_sub(1)?;
    let last = Place {
        row,
        column: engine.size().columns.saturating_sub(1),
    };
    let is_left_in_the_line = engine.row(row)?.leaves_a_gap() && row + 1 != engine.margins().end;
    let was_left_by_the_character = engine.cell(last)?.look == cell.look;
    let begins_the_row = place.column == 0 && cell.kind == Kind::FirstOfTwo;
    (begins_the_row && is_left_in_the_line && was_left_by_the_character).then_some(last)
}

fn character_at(engine: &Terminal, place: Place) -> Option<(Place, ReadCell)> {
    let first = match engine.cell(place) {
        Some(cell) if cell.kind == Kind::SecondOfTwo => Place {
            row: place.row,
            column: place.column.saturating_sub(1),
        },
        Some(_) | None => place,
    };
    Some((first, engine.cell(first)?))
}
