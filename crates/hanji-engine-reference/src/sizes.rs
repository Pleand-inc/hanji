use hanji_engine::terminal::{Color, Kind, Look, Place, Row, ScreenInUse, Size, Span, Terminal};
use libghostty_vt::screen::RowSemanticPrompt;

use crate::allowed::FIRST_PLACE;
use crate::engine_side::{CursorInItsLine, ends_softly, rows_of, rows_with_the_history_of};
use crate::failure::Failure;
use crate::moment::{MarkedPrompt, Moment, Standing, Writer};
use crate::reference_side::Reference;
use crate::rewriting::{
    NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, has_only_a_background, look_as_a_sequence, to_the_place,
};
use crate::shown::{Shown, ShownCell};
use crate::stand_ins::Character;

const END_OF_A_COMMAND: &str = "\x1B]133;D\x1B\\";
const SWITCH_TO_THE_ALTERNATE_SCREEN: &str = "\x1B[?47h";
const SWITCH_TO_THE_MAIN_SCREEN: &str = "\x1B[?47l";

pub fn treat_the_prompt_as_the_engine_does(
    reference: &mut Reference,
    moment: &mut Moment,
) -> Result<bool, Failure> {
    let before = moment.before;
    let is_at_a_prompt = moment.trail.is_at_a_prompt;
    if before.screen == ScreenInUse::Alternate {
        return Ok(false);
    }
    let marked = before
        .prompt
        .filter(|_| moment.changes_the_columns())
        .filter(|_| moment.step().is_none());
    let Some(prompt) = marked else {
        let ends =
            is_at_a_prompt && (moment.step().is_none() || moment.enters_the_alternate_screen());
        if ends {
            end_the_prompt(reference, moment);
        }
        return Ok(ends);
    };
    if is_at_a_prompt && is_treated_alike(reference, prompt, &before)? {
        return Ok(false);
    }
    end_the_prompt(reference, moment);
    reference.take(b"\x1B[m\x1B[r");
    if prompt.rows_in_the_history > 0 {
        empty_every_row_and_those_above(reference, moment, prompt.rows_in_the_history)?;
    } else {
        end_the_line_above_the_prompt(reference, moment, prompt)?;
        let first = prompt.row + 1;
        let rows = before.size.rows;
        reference.take(format!("\x1B[m\x1B[{first};1H\x1B[{rows}M").as_bytes());
    }
    let is_above_the_prompt = prompt.rows_in_the_history == 0 && before.cursor.row < prompt.row;
    if is_above_the_prompt && before.is_a_wrap_pending {
        let written = character_written_again(reference, moment, before.cursor)?;
        reference.take(written.as_bytes());
        return Ok(true);
    }
    let last_column = moment.after.size.columns.saturating_sub(1);
    let place = Place {
        row: before.cursor.row,
        column: if is_above_the_prompt {
            before.cursor.column
        } else {
            before.cursor.column.min(last_column)
        },
    };
    reference.take(format!("{}\x1B[{}m", to_the_place(place), moment.look_in_use).as_bytes());
    moment.before.cursor = place;
    moment.before.is_a_wrap_pending = false;
    Ok(true)
}

fn end_the_prompt(reference: &mut Reference, moment: &mut Moment) {
    reference.take(END_OF_A_COMMAND.as_bytes());
    moment.trail.is_at_a_prompt = false;
}

fn is_treated_alike(
    reference: &Reference,
    prompt: MarkedPrompt,
    before: &Standing,
) -> Result<bool, Failure> {
    let row = before.cursor.row;
    if before.is_a_wrap_pending || prompt.rows_in_the_history > 0 || row < prompt.row {
        return Ok(false);
    }
    let mut is_in_a_continuation = false;
    for later in (prompt.row + 1..=row).rev() {
        match reference.part_of_a_prompt_in(later)? {
            RowSemanticPrompt::Prompt => return Ok(false),
            RowSemanticPrompt::None if is_in_a_continuation => return Ok(false),
            RowSemanticPrompt::None => {}
            RowSemanticPrompt::Continuation => is_in_a_continuation = true,
        }
    }
    Ok(reference.part_of_a_prompt_in(prompt.row)? == RowSemanticPrompt::Prompt)
}

fn end_the_line_above_the_prompt(
    reference: &mut Reference,
    moment: &mut Moment,
    prompt: MarkedPrompt,
) -> Result<(), Failure> {
    match prompt.row.checked_sub(1) {
        Some(row_above) => end_the_row(reference, moment, row_above),
        None => end_the_history(reference, moment, moment.before.size.rows),
    }
}

fn end_the_row(reference: &mut Reference, moment: &mut Moment, row: u16) -> Result<(), Failure> {
    if !reference.row_goes_on(row)? {
        return Ok(());
    }
    let last = Place {
        row,
        column: moment.before.size.columns.saturating_sub(1),
    };
    let cell = reference.cell_at(last)?;
    let written = if cell.kind != Kind::Empty {
        character_written_again(reference, moment, last)?
    } else if cell.look.background == Color::Default || has_only_a_background(cell.look) {
        String::new()
    } else {
        moment.trail.last_writer_to_the_reference = Writer::Comparison;
        let empty = moment.stand_ins.stand_in_for(&Character {
            text: String::new(),
            kind: Kind::Empty,
        });
        [NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, &empty].concat()
    };
    let erased = [
        to_the_place(last).as_str(),
        &look_as_a_sequence(cell.look),
        "\x1B[K",
    ]
    .concat();
    reference.take([erased, written].concat().as_bytes());
    Ok(())
}

fn empty_every_row_and_those_above(
    reference: &mut Reference,
    moment: &mut Moment,
    rows_above: u16,
) -> Result<(), Failure> {
    let size = moment.before.size;
    let rows = size.rows.saturating_add(rows_above);
    reference.take(format!("\x1B[{};1H", size.rows).as_bytes());
    reference.stand_at_the_size(Size { rows, ..size })?;
    end_the_history(reference, moment, rows)?;
    reference.take(format!("\x1B[m\x1B[1;1H\x1B[J\x1B[{rows};1H").as_bytes());
    reference.stand_at_the_size(size)
}

fn end_the_history(
    reference: &mut Reference,
    moment: &mut Moment,
    rows: u16,
) -> Result<(), Failure> {
    if !reference.last_row_of_the_history_goes_on()? {
        return Ok(());
    }
    let size = Size {
        rows,
        ..moment.before.size
    };
    let with_one_more = size.rows.saturating_add(1);
    reference.take(format!("\x1B[{};1H", size.rows).as_bytes());
    reference.stand_at_the_size(Size {
        rows: with_one_more,
        ..size
    })?;
    end_the_row(reference, moment, 0)?;
    reference.take(format!("\x1B[{with_one_more};1H").as_bytes());
    reference.stand_at_the_size(size)
}

pub fn keep_the_cursor_on_its_wide_character(
    engine: &Terminal,
    reference: &mut Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let place = engine.cursor();
    let stands_on_a_wide_character = place.column == 0
        && engine
            .cell(place)
            .is_some_and(|cell| cell.kind == Kind::FirstOfTwo);
    let was_wrapped = moment.changes_the_columns() || moment.leaves_the_alternate_screen();
    if !was_wrapped || !stands_on_a_wide_character {
        return Ok(false);
    }
    let there = reference.screen()?.cursor;
    if there.column != engine.size().columns.saturating_sub(1)
        || reference.cell_at(there)?.kind != Kind::Empty
    {
        return Ok(false);
    }
    let next = Place {
        row: there.row.saturating_add(1),
        column: 0,
    };
    let goes_on_with_it =
        next.row < engine.size().rows && reference.cell_at(next)?.kind == Kind::FirstOfTwo;
    if goes_on_with_it {
        reference.take(to_the_place(next).as_bytes());
    }
    Ok(goes_on_with_it)
}

pub fn place_the_rows_as_the_engine_does(
    engine: &Terminal,
    reference: &mut Reference,
    moment: &mut Moment,
) -> Result<bool, Failure> {
    if engine.screen_in_use() == ScreenInUse::Alternate {
        return Ok(false);
    }
    let mut there = reference.screen()?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    let here = rows_of(engine);
    let row_of_the_cursor = engine.cursor().row;
    let with_the_same_looks = ways_between(&here, &there, are_the_same);
    let ways = if with_the_same_looks.is_empty() {
        ways_between(&here, &there, are_the_same_beside_the_look_of_a_gap)
    } else {
        with_the_same_looks
    };
    let way = ways
        .into_iter()
        .min_by_key(|way| {
            (
                way.row_after(there.cursor.row) != Some(row_of_the_cursor),
                way.count(),
            )
        })
        .filter(|way| way.count() > 0);
    let Some(way) = way else {
        return Ok(false);
    };
    let size = engine.size();
    if moment.trail.is_at_a_prompt {
        end_the_prompt(reference, moment);
    }
    reference.take(b"\x1B[m");
    match way {
        Way::Down(count) => bring_rows_back(reference, size, count)?,
        Way::Up(count) => send_rows_away(reference, size, count)?,
    }
    let came_from_the_alternate_screen = moment.step().is_some();
    if came_from_the_alternate_screen {
        let Span { first, end } = moment.after.margins;
        reference.take(format!("\x1B[{};{end}r", first + 1).as_bytes());
    }
    let stays_in_its_row = came_from_the_alternate_screen && there.cursor.row == row_of_the_cursor;
    let had_left_the_screen = matches!(way, Way::Down(_))
        && is_the_place_of_a_cursor_whose_row_left(there.cursor, moment);
    let is_brought_back = had_left_the_screen && stands_at_the_same_cell(engine, moment);
    let place = if is_brought_back {
        engine.cursor()
    } else if stays_in_its_row || had_left_the_screen && row_of_the_cursor == 0 {
        there.cursor
    } else {
        Place {
            row: way.row_after(there.cursor.row).unwrap_or(0),
            column: there.cursor.column,
        }
    };
    reference.take(format!("{}\x1B[{}m", to_the_place(place), moment.look_in_use).as_bytes());
    if there.is_a_wrap_pending || is_brought_back && engine.is_a_wrap_pending() {
        let written = character_written_again(reference, moment, place)?;
        reference.take(written.as_bytes());
    }
    Ok(true)
}

fn is_the_place_of_a_cursor_whose_row_left(place: Place, moment: &Moment) -> bool {
    let behind_the_pending_wrap = Place { row: 0, column: 1 };
    let was_a_wrap_pending = moment
        .cursor_before_the_size
        .is_some_and(|cursor| cursor.is_a_wrap_pending);
    place == FIRST_PLACE || was_a_wrap_pending && place == behind_the_pending_wrap
}

fn stands_at_the_same_cell(engine: &Terminal, moment: &Moment) -> bool {
    moment
        .cursor_before_the_size
        .is_some_and(|before| before.stands_at_the_cell_of(CursorInItsLine::of(engine)))
}

pub fn shows_other_rows(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let mut there = reference.screen()?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    Ok(there.rows != rows_of(engine))
}

pub fn differs_in_looks_alone(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let mut there = reference.screen()?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    let here = rows_of(engine);
    let cells = here.iter().flatten().zip(there.rows.iter().flatten());
    let differs_in_a_row_with_text = here
        .iter()
        .zip(&there.rows)
        .any(|(here, there)| has_text(here) && here != there);
    Ok(differs_in_a_row_with_text
        && there.cursor == engine.cursor()
        && cells
            .into_iter()
            .all(|(here, there)| here.kind == there.kind && here.points == there.points))
}

pub fn differs_in_rows_with_a_background(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    if engine.screen_in_use() == ScreenInUse::Alternate {
        return Ok(false);
    }
    let mut there = reference.screen()?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    let here = rows_of(engine);
    let holds_a_background = here
        .iter()
        .chain(&there.rows)
        .any(|row| is_a_row_with_a_background_alone(row));
    let stands_in_other_rows = here
        .iter()
        .zip(&there.rows)
        .any(|(here, there)| has_text(here) != has_text(there));
    let (fewer, more) = {
        let (here, there) = (rows_with_text(&here), rows_with_text(&there.rows));
        if here.len() < there.len() {
            (here, there)
        } else {
            (there, here)
        }
    };
    let holds_the_same_text = fewer.is_empty()
        || more
            .windows(fewer.len())
            .any(|rows| rows == fewer.as_slice());
    let has_no_text = more.is_empty();
    Ok(holds_a_background
        && (holds_the_same_text && stands_in_other_rows
            || has_no_text && lets_the_row_of_the_cursor_leave(engine, reference, moment)?))
}

fn lets_the_row_of_the_cursor_leave(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let there = reference.cursor()?;
    Ok(engine.cursor() != there
        && is_the_place_of_a_cursor_whose_row_left(there, moment)
        && reference.count_of_rows_of_the_history()? > engine.count_of_rows_of_the_history())
}

pub fn lets_the_empty_rows_of_the_engine_leave(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let first = engine.count_of_rows_of_the_history();
    let here = rows_of(engine);
    let mut there = screen_with_the_history_of(reference)?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    let from_there = there.rows.iter().skip(first).take(here.len());
    Ok(!here.iter().any(|row| has_text(row))
        && shows_other_rows(engine, reference, moment)?
        && from_there.eq(&here))
}

fn has_text(row: &[ShownCell]) -> bool {
    row.iter().any(|cell| cell.kind != Kind::Empty)
}

fn is_a_row_with_a_background_alone(row: &[ShownCell]) -> bool {
    row.iter().all(|cell| cell.kind == Kind::Empty)
        && row
            .iter()
            .any(|cell| cell.look.background != Color::Default)
}

fn rows_with_text(rows: &[Vec<ShownCell>]) -> Vec<&Vec<ShownCell>> {
    rows.iter().filter(|row| has_text(row)).collect()
}

pub fn holds_other_lines(engine: &Terminal, reference: &Reference) -> Result<bool, Failure> {
    for row in 0..engine.size().rows {
        if ends_softly(engine, row) != reference.row_goes_on(row)? {
            return Ok(true);
        }
    }
    let count = engine.count_of_rows_of_the_history();
    if count != reference.count_of_rows_of_the_history()? {
        return Ok(true);
    }
    let history = engine
        .rows_of_the_history(0, count)
        .map_err(Failure::Engine)?;
    for (index, row) in history.iter().enumerate() {
        if row.ends_softly() != reference.row_of_the_history_goes_on(index)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn screen_with_the_history_of(reference: &Reference) -> Result<Shown, Failure> {
    let mut shown = reference.screen()?;
    let history = (0..reference.count_of_rows_of_the_history()?)
        .map(|row| reference.row_of_the_history(row))
        .collect::<Result<Vec<_>, _>>()?;
    shown.rows.splice(0..0, history);
    Ok(shown)
}

pub fn shows_a_gap_whose_look_the_engine_alone_has(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    if engine.screen_in_use() == ScreenInUse::Alternate
        || !shows_other_rows(engine, reference, moment)?
    {
        return Ok(false);
    }
    let mut there = screen_with_the_history_of(reference)?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    let go_on = (0..reference.count_of_rows_of_the_history()?)
        .map(|row| reference.row_of_the_history_goes_on(row))
        .chain((0..engine.size().rows).map(|row| reference.row_goes_on(row)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(are_the_same_beside_the_looks_of_gaps(
        &lines_of(rows_with_the_history_of(engine)?, rows_that_go_on(engine)?),
        &lines_of(there.rows, go_on),
    ))
}

pub fn shows_a_row_with_a_gap_whose_look_the_engine_alone_has(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let mut there = reference.screen()?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    Ok(engine.screen_in_use() == ScreenInUse::Main
        && are_the_same_beside_the_looks_of_gaps(&rows_of(engine), &there.rows))
}

fn are_the_same_beside_the_looks_of_gaps(
    here: &[Vec<ShownCell>],
    there: &[Vec<ShownCell>],
) -> bool {
    here != there
        && here.len() == there.len()
        && here
            .iter()
            .zip(there)
            .all(|(here, there)| is_the_same_beside_the_looks_of_gaps(here, there))
}

fn rows_that_go_on(engine: &Terminal) -> Result<Vec<bool>, Failure> {
    let history = engine
        .rows_of_the_history(0, engine.count_of_rows_of_the_history())
        .map_err(Failure::Engine)?;
    Ok(history
        .iter()
        .map(Row::ends_softly)
        .chain((0..engine.size().rows).map(|row| ends_softly(engine, row)))
        .collect())
}

fn lines_of(rows: Vec<Vec<ShownCell>>, go_on: Vec<bool>) -> Vec<Vec<ShownCell>> {
    let mut lines = vec![Vec::new()];
    for (row, goes_on) in rows.into_iter().zip(go_on) {
        if let Some(line) = lines.last_mut() {
            line.extend(row);
        }
        if !goes_on {
            lines.push(Vec::new());
        }
    }
    for line in &mut lines {
        while line.last().is_some_and(is_empty_without_a_look) {
            line.pop();
        }
    }
    while lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    lines
}

fn is_empty_without_a_look(cell: &ShownCell) -> bool {
    cell.kind == Kind::Empty && cell.look == Look::default()
}

fn is_the_same_beside_the_looks_of_gaps(here: &[ShownCell], there: &[ShownCell]) -> bool {
    let is_empty = |cell: &ShownCell| cell.kind == Kind::Empty;
    there.len() <= here.len()
        && here
            .iter()
            .zip(there)
            .all(|(here, there)| here == there || is_empty(here) && is_empty_without_a_look(there))
        && here.iter().skip(there.len()).all(is_empty)
}

pub fn has_another_count_of_empty_rows_in_the_history(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let count = engine.count_of_rows_of_the_history();
    let count_there = reference.count_of_rows_of_the_history()?;
    if engine.screen_in_use() == ScreenInUse::Alternate || count == count_there {
        return Ok(false);
    }
    let mut there = screen_with_the_history_of(reference)?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    let holds_a_background = there
        .rows
        .iter()
        .any(|row| is_a_row_with_a_background_alone(row));
    if count < count_there && !holds_a_background {
        return Ok(false);
    }
    let here = rows_with_the_history_of(engine)?;
    Ok(text_up_to_the_last_row_with_text(&here) == text_up_to_the_last_row_with_text(&there.rows))
}

fn text_up_to_the_last_row_with_text(rows: &[Vec<ShownCell>]) -> Vec<(Kind, &[char])> {
    let count = rows
        .iter()
        .rposition(|row| has_text(row))
        .map_or(0, |last| last + 1);
    rows.iter()
        .take(count)
        .flatten()
        .map(|cell| (cell.kind, cell.points.as_slice()))
        .collect()
}

pub fn has_further_empty_lines_in_the_history(
    engine: &Terminal,
    reference: &Reference,
) -> Result<bool, Failure> {
    let first = engine.count_of_rows_of_the_history();
    let end = reference.count_of_rows_of_the_history()?;
    for row in first.saturating_sub(1)..end {
        let is_a_further_one = row >= first;
        if reference.row_of_the_history_goes_on(row)?
            || is_a_further_one && !reference.row_of_the_history_is_empty(row)?
        {
            return Ok(false);
        }
    }
    Ok(first < end)
}

pub fn keeps_an_empty_row_that_the_engine_lets_go(
    engine: &Terminal,
    reference: &Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let mut there = reference.screen()?;
    moment.stand_ins.show_what_they_stand_for(&mut there);
    let ends_in_an_empty_row = there
        .rows
        .last()
        .is_some_and(|row| row.iter().all(|cell| cell.kind == Kind::Empty));
    let lets_more_rows_leave =
        reference.count_of_rows_of_the_history()? > engine.count_of_rows_of_the_history();
    let gets_fewer_rows = moment.after.size.rows < moment.before.size.rows;
    Ok(ends_in_an_empty_row
        && (gets_fewer_rows && lets_more_rows_leave
            || shows_other_rows(engine, reference, moment)?))
}

#[derive(Clone, Copy, Debug)]
enum Way {
    Down(u16),
    Up(u16),
}

impl Way {
    fn count(self) -> u16 {
        match self {
            Self::Down(count) | Self::Up(count) => count,
        }
    }

    fn row_after(self, row: u16) -> Option<u16> {
        match self {
            Self::Down(count) => row.checked_add(count),
            Self::Up(count) => row.checked_sub(count),
        }
    }
}

type SamenessOfRows = fn(&[ShownCell], &[ShownCell]) -> bool;

fn are_the_same(row: &[ShownCell], same: &[ShownCell]) -> bool {
    row == same
}

fn ways_between(here: &[Vec<ShownCell>], there: &Shown, are_the_same: SamenessOfRows) -> Vec<Way> {
    let there = there.rows.as_slice();
    let follows = |upper: &[Vec<ShownCell>], lower: &[Vec<ShownCell>], count: usize| {
        upper
            .iter()
            .zip(lower.iter().skip(count))
            .all(|(row, same)| are_the_same(row, same))
            && ends_in_empty_rows(upper, count)
    };
    (0..here.len())
        .filter_map(|count| Some((u16::try_from(count).ok()?, count)))
        .flat_map(|(rows, count)| {
            let down = follows(there, here, count).then_some(Way::Down(rows));
            let up = follows(here, there, count).then_some(Way::Up(rows));
            [down, up]
        })
        .flatten()
        .collect()
}

fn ends_in_empty_rows(rows: &[Vec<ShownCell>], count: usize) -> bool {
    let first = rows.len().saturating_sub(count);
    rows.iter()
        .skip(first)
        .flatten()
        .all(|cell| cell.kind == Kind::Empty)
}

fn are_the_same_beside_the_look_of_a_gap(row: &[ShownCell], same: &[ShownCell]) -> bool {
    match (row, same) {
        ([cells @ .., last], [same @ .., last_too]) => {
            let end_empty = last.kind == Kind::Empty && last_too.kind == Kind::Empty;
            cells == same && (last == last_too || end_empty)
        }
        _ => row == same,
    }
}

fn bring_rows_back(reference: &mut Reference, size: Size, count: u16) -> Result<(), Failure> {
    let rows = size.rows.saturating_sub(count);
    reference.take(b"\x1B[1;1H");
    reference.stand_at_the_size(Size { rows, ..size })?;
    reference.take(format!("\x1B[{rows};1H").as_bytes());
    reference.stand_at_the_size(size)
}

fn send_rows_away(reference: &mut Reference, size: Size, count: u16) -> Result<(), Failure> {
    let rows = size.rows.saturating_sub(count);
    if rows == 1 {
        reference.take(format!("\x1B[{};1H", size.rows).as_bytes());
        reference.take("\x1BD".repeat(usize::from(count)).as_bytes());
        return Ok(());
    }
    reference.take(format!("\x1B[{};1H", size.rows).as_bytes());
    reference.stand_at_the_size(Size { rows, ..size })?;
    reference.take(b"\x1B[1;1H");
    reference.stand_at_the_size(size)
}

pub fn character_written_again(
    reference: &Reference,
    moment: &mut Moment,
    place: Place,
) -> Result<String, Failure> {
    moment.trail.last_writer_to_the_reference = Writer::Comparison;
    let mut place = place;
    let mut cell = reference.cell_at(place)?;
    if cell.kind == Kind::SecondOfTwo {
        place.column = place.column.saturating_sub(1);
        cell = reference.cell_at(place)?;
    }
    if cell.kind == Kind::Empty && moment.after.screen == ScreenInUse::Alternate {
        let empty = moment.stand_ins.stand_in_for(&Character {
            text: String::new(),
            kind: Kind::Empty,
        });
        return Ok(format!(
            "{}{}{NEXT_CHARACTER_IN_THE_SET_OF_LETTERS}{empty}\x1B[{}m",
            to_the_place(place),
            look_as_a_sequence(cell.look),
            moment.look_in_use
        ));
    }
    if cell.kind == Kind::Empty {
        let rows_up_to_it = place.row + 1;
        return Ok(format!(
            "{SWITCH_TO_THE_ALTERNATE_SCREEN}{}x\x1B[m\x1B[{rows_up_to_it}S{SWITCH_TO_THE_MAIN_SCREEN}\x1B[{}m",
            to_the_place(place),
            moment.look_in_use
        ));
    }
    Ok([
        to_the_place(place).as_str(),
        &look_as_a_sequence(cell.look),
        NEXT_CHARACTER_IN_THE_SET_OF_LETTERS,
        &cell.points.into_iter().collect::<String>(),
        &format!("\x1B[{}m", moment.look_in_use),
    ]
    .concat())
}

pub fn keep_the_column_of_a_cursor_whose_row_left(
    engine: &Terminal,
    reference: &mut Reference,
    moment: &Moment,
) -> Result<bool, Failure> {
    let behind_the_pending_wrap = Place {
        row: 0,
        column: u16::from(moment.before.is_a_wrap_pending),
    };
    let place = engine.cursor();
    let there = reference.screen()?.cursor;
    let left = place.row == 0
        && place.column > there.column
        && [FIRST_PLACE, behind_the_pending_wrap].contains(&there);
    if left {
        reference.take(to_the_place(place).as_bytes());
    }
    Ok(left)
}

#[cfg(test)]
mod tests {
    use super::{
        has_another_count_of_empty_rows_in_the_history, lets_the_empty_rows_of_the_engine_leave,
        lets_the_row_of_the_cursor_leave, shows_a_gap_whose_look_the_engine_alone_has,
        shows_a_row_with_a_gap_whose_look_the_engine_alone_has, stands_at_the_same_cell,
    };
    use crate::engine_side::CursorInItsLine;
    use crate::moment::Moment;
    use crate::reference_side::Reference;
    use hanji_engine::terminal::{Size, Terminal};

    const SIZE: Size = Size {
        columns: 4,
        rows: 2,
    };

    fn engine_after(output: &[u8]) -> Terminal {
        let mut engine = Terminal::new(SIZE).unwrap();
        engine.take(output);
        engine
    }

    fn reference_after(output: &[u8]) -> Reference {
        let mut reference = Reference::new(SIZE).unwrap();
        reference.take(output);
        reference
    }

    #[test]
    fn an_empty_cell_is_the_same_when_as_many_cells_stand_before_it() {
        let mut engine = engine_after(b"\x1B[1;3H");
        let mut moment = Moment::at_the_start_of(&engine).unwrap();
        moment.cursor_before_the_size = Some(CursorInItsLine::of(&engine));
        assert!(stands_at_the_same_cell(&engine, &moment));
        engine.take(b"\x1B[1;2H");
        assert!(!stands_at_the_same_cell(&engine, &moment));
    }

    #[test]
    fn a_gap_is_shown_where_its_look_alone_parts_the_same_lines() {
        for (output, output_of_the_reference, is_shown) in [
            ("ab\x1B[44m\x1B[X", "ab", true),
            ("a\x1B[44m\x1B[X\x1B[m\x1B[Cb", "a\x1B[Cb", true),
            ("ab", "ab\x1B[44m\x1B[X", false),
            ("a\x1B[Cb", "a\x1B[44m\x1B[X\x1B[m\x1B[Cb", false),
            ("ab\x1B[44m\x1B[X", "a", false),
            ("ab\x1B[44m\x1B[X", "xb", false),
            ("ab\x1B[44m\x1B[X\r\nc", "ab", false),
            ("abcde\x1B[44m\x1B[X", "abcd\r\ne", false),
            ("a\r\nb\r\n", "a\r\nb", false),
            ("ab\x1B[44m\x1B[X\x1B[m\r\n\n", "ab\r\n\n", false),
            ("\x1B[?47hab\x1B[44m\x1B[X", "\x1B[?47hab", false),
        ] {
            let engine = engine_after(output.as_bytes());
            let reference = reference_after(output_of_the_reference.as_bytes());
            let moment = Moment::at_the_start_of(&engine).unwrap();
            assert_eq!(
                shows_a_gap_whose_look_the_engine_alone_has(&engine, &reference, &moment).unwrap(),
                is_shown,
                "{output:?} {output_of_the_reference:?}"
            );
        }
    }

    #[test]
    fn another_count_of_rows_is_one_of_empty_rows_when_the_text_is_the_same() {
        let engine = engine_after(b"a\r\n\n\n");
        let moment = Moment::at_the_start_of(&engine).unwrap();
        for (output, is_another_count) in [
            ("a\r\n\n", true),
            ("a\r\n\n\n\x1B[44m\n", true),
            ("a\r\n\n\n\n", false),
            ("a\r\n\n\n", false),
            ("b\r\n\n", false),
        ] {
            let reference = reference_after(output.as_bytes());
            assert_eq!(
                has_another_count_of_empty_rows_in_the_history(&engine, &reference, &moment)
                    .unwrap(),
                is_another_count,
                "{output:?}"
            );
        }
    }

    #[test]
    fn empty_rows_left_where_the_history_and_the_screen_hold_them_together() {
        let two_red_rows = "\x1B[41m\x1B[J\x1B[2;1H";
        for (output, output_of_the_reference, left) in [
            (
                "\x1B[41m\x1B[J",
                [two_red_rows, "\x1B[44m\n"].concat(),
                true,
            ),
            ("\x1B[41m\x1B[J", [two_red_rows, "\n"].concat(), false),
            (
                "\x1B[44m\x1B[J",
                [two_red_rows, "\x1B[42m\n"].concat(),
                false,
            ),
            ("a", "a\r\n\x1B[44m\n".to_owned(), false),
        ] {
            let engine = engine_after(output.as_bytes());
            let reference = reference_after(output_of_the_reference.as_bytes());
            let moment = Moment::at_the_start_of(&engine).unwrap();
            assert_eq!(
                lets_the_empty_rows_of_the_engine_leave(&engine, &reference, &moment).unwrap(),
                left,
                "{output:?} {output_of_the_reference:?}"
            );
        }
    }

    #[test]
    fn a_row_with_a_gap_is_shown_on_the_main_screen_alone() {
        for (output, output_of_the_reference, is_shown) in [
            ("ab\x1B[44m\x1B[X", "ab", true),
            ("ab", "ab", false),
            ("\x1B[?47hab\x1B[44m\x1B[X", "\x1B[?47hab", false),
        ] {
            let engine = engine_after(output.as_bytes());
            let reference = reference_after(output_of_the_reference.as_bytes());
            let moment = Moment::at_the_start_of(&engine).unwrap();
            assert_eq!(
                shows_a_row_with_a_gap_whose_look_the_engine_alone_has(
                    &engine, &reference, &moment
                )
                .unwrap(),
                is_shown,
                "{output:?} {output_of_the_reference:?}"
            );
        }
    }

    #[test]
    fn a_cursor_whose_row_left_stands_in_the_first_place() {
        let engine = engine_after(b"\x1B[2;1H");
        let moment = Moment::at_the_start_of(&engine).unwrap();
        for (output, left) in [
            ("\n\n\n\x1B[1;1H", true),
            ("\n\n\n\x1B[1;2H", false),
            ("\x1B[1;1H", false),
        ] {
            let reference = reference_after(output.as_bytes());
            assert_eq!(
                lets_the_row_of_the_cursor_leave(&engine, &reference, &moment).unwrap(),
                left
            );
        }
    }
}
