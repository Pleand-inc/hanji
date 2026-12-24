#![cfg(test)]

use hanji_engine::terminal::{Kind, Row, Size, Terminal};
use serde::Deserialize;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const GAP: i32 = 0;
const BEFORE_THE_FIRST_NARROW_CHARACTER: u32 = 0x100;
const BEFORE_THE_FIRST_WIDE_CHARACTER: u32 = 0xAC00;

const LINES: Model = Model {
    file: "lines.qnt",
    replay,
};

#[derive(Deserialize)]
struct ModelCharacter {
    number: Number,
    cells: Number,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelRow {
    characters: Vec<ModelCharacter>,
    ends_softly: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelTerminal {
    columns: Number,
    history: Vec<ModelRow>,
    screen: Vec<ModelRow>,
    row_of_the_cursor: Number,
    is_on_the_alternate: bool,
    steps: Number,
}

#[derive(Deserialize)]
struct Act {
    #[serde(rename = "act")]
    name: String,
    cells: Number,
    columns: Number,
    rows: Number,
}

#[derive(Debug, PartialEq, Eq)]
struct Standing {
    row: i32,
    is_a_wrap_pending: bool,
}

type Rows = Vec<(String, bool)>;

#[derive(Debug, PartialEq, Eq)]
struct Shown {
    history: Rows,
    main_screen: Option<(Rows, Standing)>,
}

fn character_of(number: Number, cells: Number) -> char {
    let before_the_first = if cells.0 == 1 {
        BEFORE_THE_FIRST_NARROW_CHARACTER
    } else {
        BEFORE_THE_FIRST_WIDE_CHARACTER
    };
    char::from_u32(before_the_first + u32::try_from(number.0).unwrap()).unwrap()
}

fn row_in_the_model(row: &ModelRow) -> (String, bool) {
    let text: String = row
        .characters
        .iter()
        .map(|character| match character.number {
            Number(GAP) => '.',
            number => character_of(number, character.cells),
        })
        .collect();
    (text.trim_end_matches('.').to_owned(), row.ends_softly)
}

fn cells_of(row: &ModelRow) -> i32 {
    row.characters
        .iter()
        .map(|character| character.cells.0)
        .sum()
}

fn shown_in_the_model(terminal: &ModelTerminal) -> Shown {
    let row = usize::try_from(terminal.row_of_the_cursor.0).unwrap();
    let standing = Standing {
        row: terminal.row_of_the_cursor.0,
        is_a_wrap_pending: cells_of(&terminal.screen[row]) == terminal.columns.0,
    };
    let screen = terminal.screen.iter().map(row_in_the_model).collect();
    Shown {
        history: terminal.history.iter().map(row_in_the_model).collect(),
        main_screen: (!terminal.is_on_the_alternate).then_some((screen, standing)),
    }
}

fn row_of(row: &Row) -> (String, bool) {
    let mut text = String::new();
    for (column, cell) in (0..).zip(row.cells()) {
        match cell.kind() {
            Kind::OneCell | Kind::FirstOfTwo => text.extend(row.points_at(column).as_slice()),
            Kind::Empty => text.push('.'),
            Kind::SecondOfTwo => {}
        }
    }
    (text.trim_end_matches('.').to_owned(), row.ends_softly())
}

fn shown_by(terminal: &Terminal, is_on_the_alternate: bool) -> Shown {
    let screen = (0..terminal.size().rows)
        .map(|row| row_of(terminal.row(row).unwrap()))
        .collect();
    let standing = Standing {
        row: i32::from(terminal.cursor().row),
        is_a_wrap_pending: terminal.is_a_wrap_pending(),
    };
    let history = terminal
        .rows_of_the_history(0, terminal.count_of_rows_of_the_history())
        .unwrap();
    Shown {
        history: history.iter().map(row_of).collect(),
        main_screen: (!is_on_the_alternate).then_some((screen, standing)),
    }
}

fn size_in(act: &Act) -> Size {
    Size {
        columns: u16::try_from(act.columns.0).unwrap(),
        rows: u16::try_from(act.rows.0).unwrap(),
    }
}

fn take(terminal: &mut Terminal, act: &Act, before: &ModelTerminal) {
    let bytes = match act.name.as_str() {
        "write" => character_of(Number(before.steps.0 + 1), act.cells).to_string(),
        "endTheLine" => "\r\n".to_owned(),
        "switch" if before.is_on_the_alternate => "\x1B[?1049l".to_owned(),
        "switch" => "\x1B[?1049h".to_owned(),
        "resize" => {
            terminal.change_the_size(size_in(act)).unwrap();
            return;
        }
        act => panic!("the replay has no act {act}"),
    };
    terminal.take(bytes.as_bytes());
}

fn replay(states: &[State]) -> Result<(), String> {
    let mut terminal = Terminal::new(size_in(&states[0].read("last"))).unwrap();
    for (index, pair) in states.windows(2).enumerate() {
        let act: Act = pair[1].read("last");
        take(&mut terminal, &act, &pair[0].read("terminal"));
        let after: ModelTerminal = pair[1].read("terminal");
        let expected = shown_in_the_model(&after);
        let shown = shown_by(&terminal, after.is_on_the_alternate);
        if shown != expected {
            return Err(format!(
                "step {} ({}): the model holds {expected:?}; the terminal holds {shown:?}",
                index + 1,
                act.name
            ));
        }
    }
    Ok(())
}

#[test]
fn a_terminal_holds_the_rows_that_the_model_holds_at_every_width() {
    LINES.is_what_the_code_does(
        ("linesToReplay", "step"),
        &["begin", "write", "endTheLine", "resize", "switch"],
    );
}

#[test]
fn a_terminal_does_not_do_what_a_model_without_a_safeguard_does() {
    LINES.is_not_what_the_code_does_in(&[
        "softEndsThatAreLost",
        "gapsThatAreKept",
        "rowsThatStayInTheHistory",
    ]);
}
