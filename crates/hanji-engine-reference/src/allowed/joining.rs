use hanji_engine::terminal::{Color, Kind, Place, ReadCell, Size, Terminal};
use hanji_engine::unicode::joins;

use super::{Given, MOST_POINTS_OF_THE_ENGINE, NOTHING};
use crate::failure::Failure;
use crate::moment::{Joined, Moment};
use crate::reference_side::Reference;
use crate::report::Row;
use crate::rewriting::{
    NEXT_CHARACTER_IN_THE_SET_OF_LETTERS, SEQUENCE_THAT_TURNS_THE_JOINING_OFF,
    SEQUENCE_THAT_TURNS_THE_JOINING_ON, empty_cell_behind_a_character, look_as_a_sequence,
};
use crate::stand_ins::Character;
use crate::steps::{Act, Step};

pub const THREE_EM_DASH: char = '\u{2E3B}';
const LAST_CHARACTER_THAT_THE_REFERENCE_JOINS_TO_NOTHING: char = '\u{FF}';
const SELECTORS: [char; 2] = ['\u{FE0E}', '\u{FE0F}'];
const JOINER: char = '\u{200D}';
const PICTOGRAPH: char = '\u{1F525}';
const SYLLABLE_THAT_MARKS_AND_LATER_LETTERS_JOIN: char = '가';
const FIRST_CELL: Place = Place { row: 0, column: 0 };
const SIZE_FOR_A_LETTER_AND_ONE_MORE: Size = Size {
    columns: 3,
    rows: 1,
};

#[derive(Debug)]
enum Fate {
    Joined(Change),
    Written(ReadCell),
    Dropped,
}

#[derive(Clone, Copy, Debug)]
struct Change {
    from: (Place, ReadCell),
    to: (Place, ReadCell),
}

pub fn joined_by_the_reference(
    reference: &Reference,
    moment: &Moment,
) -> Result<Option<Joined>, Failure> {
    let standing = &moment.before;
    let printing = moment.trail.printing;
    let is_on_the_character = match (printing.joins_into_clusters, printing.wraps) {
        (_, true) => standing.is_a_wrap_pending,
        (false, false) => false,
        (true, false) => {
            standing.is_in_the_last_column()
                && !reference.cell_at(standing.cursor)?.points.is_empty()
        }
    };
    let mut place = Place {
        row: standing.cursor.row,
        column: standing.cursor.column,
    };
    if !is_on_the_character {
        let Some(column) = place.column.checked_sub(1) else {
            return Ok(None);
        };
        place.column = column;
    }
    let mut cell = reference.cell_at(place)?;
    if cell.kind == Kind::SecondOfTwo {
        place.column = place.column.saturating_sub(1);
        cell = reference.cell_at(place)?;
    }
    let character = Character {
        text: cell.points.into_iter().collect(),
        kind: cell.kind,
    };
    Ok((!character.text.is_empty()).then_some(Joined { place, character }))
}

pub fn joins_a_character_of_16_points(moment: &Moment) -> Result<bool, Failure> {
    let next = moment.step().and_then(Step::last_character);
    let Some((held, next)) = moment.before.before_the_cursor.zip(next) else {
        return Ok(false);
    };
    let points = held.points.as_slice();
    if points.len() != MOST_POINTS_OF_THE_ENGINE {
        return Ok(false);
    }
    if moment.trail.printing.joins_into_clusters {
        return Ok(joins(points, next));
    }
    joins_a_letter_while_the_joining_is_off(next)
}

fn joins_a_letter_while_the_joining_is_off(next: char) -> Result<bool, Failure> {
    let mut engine = Terminal::new(SIZE_FOR_A_LETTER_AND_ONE_MORE).map_err(Failure::Engine)?;
    engine.take(format!("{SEQUENCE_THAT_TURNS_THE_JOINING_OFF}x{next}").as_bytes());
    let letter = engine.cell(FIRST_CELL);
    Ok(letter.is_some_and(|letter| letter.points.as_slice() == ['x', next]))
}

pub fn gets_wider_after_a_change_of_the_look(moment: &Moment) -> Result<bool, Failure> {
    let cells = moment
        .before
        .before_the_cursor
        .zip(moment.after.before_the_cursor);
    let Some((held, cell)) = cells else {
        return Ok(false);
    };
    if (held.kind, cell.kind) != (Kind::OneCell, Kind::FirstOfTwo) {
        return Ok(false);
    }
    let mut engine = Terminal::new(SIZE_FOR_A_LETTER_AND_ONE_MORE).map_err(Failure::Engine)?;
    engine.take(format!("\x1B[{}mx", moment.look_in_use).as_bytes());
    let letter = engine.cell(FIRST_CELL);
    Ok(letter.is_some_and(|letter| letter.look != cell.look))
}

pub fn given_by_the_joining(row: Row, moment: &mut Moment) -> Option<Given> {
    let character = character_alone(moment)?;
    let fate = fate_of_the_character(moment, character)?;
    let can_join = character > LAST_CHARACTER_THAT_THE_REFERENCE_JOINS_TO_NOTHING;
    let found = match &fate {
        Fate::Dropped | Fate::Written(_) if !can_join || character == THREE_EM_DASH => None,
        Fate::Dropped => row_of_a_dropped(moment, character),
        Fate::Written(cell) => row_of_a_written(moment, (character, cell)),
        Fate::Joined(change) => row_of_a_joined(moment, (character, change)),
    }?;
    if found != row {
        return None;
    }
    if row == Row::CharacterThatGetsWiderAfterAChangeOfTheLook
        && let Fate::Joined(change) = fate
    {
        return Some(Given::after(written_in_its_cells(moment, &change)));
    }
    Some(Given::instead(match fate {
        Fate::Dropped => NOTHING.to_owned(),
        Fate::Written(cell) => {
            let stand_in = moment.stand_ins.stand_in_for(&Character::of(&cell));
            [
                SEQUENCE_THAT_TURNS_THE_JOINING_OFF,
                NEXT_CHARACTER_IN_THE_SET_OF_LETTERS,
                &stand_in,
                SEQUENCE_THAT_TURNS_THE_JOINING_ON,
                moment.trail.way_of_joining(),
            ]
            .concat()
        }
        Fate::Joined(change) => written_over(moment, &change),
    }))
}

pub fn grows_in_the_reference_too(moment: &mut Moment) -> bool {
    let Some(character) = character_alone(moment) else {
        return false;
    };
    match fate_of_the_character(moment, character) {
        Some(Fate::Joined(change)) if change.from.1.kind == Kind::OneCell => {
            row_of_a_joined(moment, (character, &change))
                .is_none_or(|row| row == Row::CharacterThatGetsWiderAfterAChangeOfTheLook)
        }
        Some(Fate::Joined(_) | Fate::Written(_) | Fate::Dropped) | None => false,
    }
}

fn character_alone(moment: &Moment) -> Option<char> {
    let [Act::Character(character)] = moment.step()?.acts.as_slice() else {
        return None;
    };
    Some(*character)
}

fn fate_of_the_character(moment: &Moment, character: char) -> Option<Fate> {
    let is_there_alone = moment
        .after
        .before_the_cursor
        .is_some_and(|cell| cell.points.as_slice() == [character]);
    if !moment.changes_what_stands_before_the_cursor() && !is_there_alone {
        return Some(Fate::Dropped);
    }
    let cell = moment.after.before_the_cursor?;
    if is_there_alone || cell.points.as_slice().len() == 1 {
        return Some(Fate::Written(cell));
    }
    Some(Fate::Joined(Change {
        from: (
            moment.before.place_before_the_cursor?,
            moment.before.before_the_cursor?,
        ),
        to: (moment.after.place_before_the_cursor?, cell),
    }))
}

fn both_join_at_one_place(moment: &Moment) -> bool {
    let joined = moment.joined_by_the_reference.as_ref();
    joined.map(|joined| joined.place) == moment.before.place_before_the_cursor
}

fn shown_by_the_reference(moment: &mut Moment, character: char) -> Vec<Character> {
    let held = held_by_the_reference(moment);
    moment
        .stand_ins
        .characters_after(&format!("{held}{character}"))
}

fn held_by_the_reference(moment: &mut Moment) -> String {
    let way = moment.trail.way_of_joining();
    let Some(Joined {
        character: held, ..
    }) = &moment.joined_by_the_reference
    else {
        return way.to_owned();
    };
    let in_this_way = [way, &held.text].concat();
    let (other_way, back) = if moment.trail.printing.joins_into_clusters {
        (
            SEQUENCE_THAT_TURNS_THE_JOINING_OFF,
            SEQUENCE_THAT_TURNS_THE_JOINING_ON,
        )
    } else {
        ("", SEQUENCE_THAT_TURNS_THE_JOINING_OFF)
    };
    let in_the_other_way = [other_way, &held.text, back].concat();
    let has_its_width = |shown: Vec<Character>| {
        shown.len() == 1 && shown.iter().all(|shown| shown.kind == held.kind)
    };
    let was_written_in_the_other_way =
        !has_its_width(moment.stand_ins.characters_after(&in_this_way))
            && has_its_width(moment.stand_ins.characters_after(&in_the_other_way));
    if was_written_in_the_other_way {
        in_the_other_way
    } else {
        in_this_way
    }
}

fn is_a_pictograph(point: char) -> bool {
    joins(&[point, JOINER], PICTOGRAPH)
}

fn is_a_selector_without_a_pictograph(moment: &Moment, joined: (char, &Character)) -> bool {
    let (character, held_with_it) = joined;
    let first = held_with_it.text.chars().next();
    !moment.trail.printing.joins_into_clusters
        && SELECTORS.contains(&character)
        && !first.is_some_and(is_a_pictograph)
}

fn is_joined_by_the_reference_alone(moment: &Moment, character: char) -> bool {
    !moment.trail.printing.joins_into_clusters
        && moment.joined_by_the_reference.is_some()
        && !joins(&[SYLLABLE_THAT_MARKS_AND_LATER_LETTERS_JOIN], character)
}

fn row_of_a_dropped(moment: &mut Moment, character: char) -> Option<Row> {
    if is_joined_by_the_reference_alone(moment, character) {
        return Some(Row::CodePointThatJoinsNothingWithoutClusters);
    }
    let is_one_too_many = moment
        .before
        .before_the_cursor
        .is_some_and(|cell| cell.points.as_slice().len() == MOST_POINTS_OF_THE_ENGINE);
    if is_one_too_many {
        return None;
    }
    if !both_join_at_one_place(moment) {
        return Some(Row::CharacterThatACodePointJoins);
    }
    let held = usize::from(moment.joined_by_the_reference.is_some());
    (shown_by_the_reference(moment, character).len() != held)
        .then_some(Row::CodePointThatJoinsNothing)
}

fn row_of_a_written(moment: &mut Moment, written: (char, &ReadCell)) -> Option<Row> {
    let (character, cell) = written;
    let shown = shown_by_the_reference(moment, character);
    let stands_behind_what_is_held =
        shown.len() == 1 + usize::from(moment.joined_by_the_reference.is_some());
    if stands_behind_what_is_held && shown.last() == Some(&Character::of(cell)) {
        return None;
    }
    Some(if both_join_at_one_place(moment) {
        Row::CodePointsThatUnicodeJoins
    } else {
        Row::CharacterThatACodePointJoins
    })
}

fn row_of_a_joined(moment: &mut Moment, joined: (char, &Change)) -> Option<Row> {
    let (character, change) = joined;
    if !both_join_at_one_place(moment) {
        return Some(Row::CharacterThatACodePointJoins);
    }
    let wanted = Character::of(&change.to.1);
    match shown_by_the_reference(moment, character).as_slice() {
        [shown] if *shown == wanted => moment
            .gets_wider_after_a_change_of_the_look
            .then_some(Row::CharacterThatGetsWiderAfterAChangeOfTheLook)
            .or_else(|| row_of_a_narrower_character(change)),
        [shown] if shown.text == wanted.text => Some(Row::WidthOfALaterCodePoint),
        [shown]
            if is_a_selector_without_a_pictograph(moment, (character, &wanted))
                && wanted.text.strip_suffix(character) == Some(shown.text.as_str()) =>
        {
            Some(Row::SelectorBehindNoPictograph)
        }
        _ => Some(Row::CodePointsThatUnicodeJoins),
    }
}

fn row_of_a_narrower_character(change: &Change) -> Option<Row> {
    let (place, held) = change.from;
    let (_, cell) = change.to;
    if (held.kind, cell.kind) != (Kind::FirstOfTwo, Kind::OneCell) {
        None
    } else if cell.look.background != Color::Default {
        Some(Row::BackgroundOfAnEmptyCell)
    } else {
        (place.column == 0).then_some(Row::GapBeforeANarrowerCharacter)
    }
}

fn written_over(moment: &mut Moment, change: &Change) -> String {
    let (from, _) = change.from;
    let (to, cell) = change.to;
    let room = if from == to {
        room_in_the_same_row(moment, change)
    } else {
        format!(
            "\x1B[{}G{NEXT_CHARACTER_IN_THE_SET_OF_LETTERS}{}",
            moment.before.size.columns,
            moment.stand_ins.stand_in_for(&Character::of(&cell))
        )
    };
    [room, written_in_its_cells(moment, change)].concat()
}

fn written_in_its_cells(moment: &mut Moment, change: &Change) -> String {
    let look_in_use = format!("\x1B[{}m", moment.look_in_use);
    let (to, cell) = change.to;
    let stand_in = moment.stand_ins.stand_in_for(&Character::of(&cell));
    let look = look_as_a_sequence(cell.look);
    let (overwriting, inserting) = if moment.trail.printing.inserts {
        ("\x1B[4l", "\x1B[4h")
    } else {
        ("", "")
    };
    let back = if moment.after.is_a_wrap_pending {
        String::new()
    } else {
        format!("\x1B[{}G", moment.after.cursor.column + 1)
    };
    [
        overwriting,
        &format!("\x1B[{}G", to.column + 1),
        &look,
        NEXT_CHARACTER_IN_THE_SET_OF_LETTERS,
        &stand_in,
        &look_in_use,
        inserting,
        &back,
    ]
    .concat()
}

fn room_in_the_same_row(moment: &mut Moment, change: &Change) -> String {
    let (place, held) = change.from;
    let (_, cell) = change.to;
    let first = place.column + 1;
    match (held.kind, cell.kind) {
        (Kind::OneCell, Kind::FirstOfTwo) if moment.trail.printing.inserts => {
            format!("\x1B[{}G\x1B[@", first + 1)
        }
        (Kind::OneCell, Kind::FirstOfTwo) => format!("\x1B[{}G\x1B[X", first + 1),
        (Kind::FirstOfTwo, Kind::OneCell) => [
            format!("\x1B[4l\x1B[{first}G{NEXT_CHARACTER_IN_THE_SET_OF_LETTERS}x\x1B[{first}G")
                .as_str(),
            empty_cell_behind_a_character(moment, cell.look).as_str(),
        ]
        .concat(),
        (
            Kind::Empty | Kind::OneCell | Kind::FirstOfTwo | Kind::SecondOfTwo,
            Kind::Empty | Kind::OneCell | Kind::FirstOfTwo | Kind::SecondOfTwo,
        ) => String::new(),
    }
}
