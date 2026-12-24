#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};

use hanji_engine::terminal::{Row, Size, Terminal};
use serde::Deserialize;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const ROWS: u16 = 2;
const NARROW: u16 = 10;
const WIDE: u16 = 12;
const CHARACTER_BEFORE_THE_FIRST_TEXT: u32 = 0x100;

const CHANGED_ROWS: Model = Model {
    file: "rows-changed.qnt",
    replay,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelTerminal {
    in_use: String,
    changes: Number,
}

#[derive(Deserialize)]
struct ModelContent {
    text: Number,
    columns: Number,
}

#[derive(Deserialize)]
struct Map<Key, Value> {
    #[serde(rename = "#map")]
    pairs: Vec<(Key, Value)>,
}

#[derive(Deserialize)]
struct Set<Item> {
    #[serde(rename = "#set")]
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct ModelCaller {
    rows: Map<Number, ModelContent>,
}

#[derive(Deserialize)]
struct Act {
    #[serde(rename = "act")]
    name: String,
    place: Number,
    caller: String,
    given: Set<Number>,
}

type Content = (String, usize);

#[derive(Default)]
struct Caller {
    number: Option<u64>,
    rows: BTreeMap<i32, Content>,
}

struct Replayed {
    terminal: Terminal,
    bytes_of_the_call: String,
    callers: BTreeMap<String, Caller>,
}

fn character_of(text: Number) -> String {
    match text {
        Number(0) => String::new(),
        Number(text) => {
            char::from_u32(CHARACTER_BEFORE_THE_FIRST_TEXT + u32::try_from(text).unwrap())
                .unwrap()
                .to_string()
        }
    }
}

fn content_in_the_model(content: &ModelContent) -> Content {
    let ModelContent { text, columns } = content;
    (character_of(*text), usize::try_from(columns.0).unwrap())
}

fn content_of(row: &Row) -> Content {
    let columns = u16::try_from(row.cells().len()).unwrap();
    let text = (0..columns)
        .flat_map(|column| row.points_at(column).as_slice().to_vec())
        .collect();
    (text, row.cells().len())
}

impl Replayed {
    fn new() -> Self {
        let size = Size {
            columns: NARROW,
            rows: ROWS,
        };
        Self {
            terminal: Terminal::new(size).unwrap(),
            bytes_of_the_call: String::new(),
            callers: BTreeMap::new(),
        }
    }

    fn end_the_call(&mut self) {
        if !self.bytes_of_the_call.is_empty() {
            self.terminal.take(self.bytes_of_the_call.as_bytes());
            self.bytes_of_the_call.clear();
        }
    }

    fn change(&mut self, act: &Act, terminal: (&ModelTerminal, &ModelTerminal)) {
        let (before, after) = terminal;
        match act.name.as_str() {
            "write" => {
                let place = format!("\x1B[{};1H", act.place.0);
                self.bytes_of_the_call.push_str(&place);
                self.bytes_of_the_call
                    .push_str(&character_of(after.changes));
            }
            "scroll" => self.bytes_of_the_call.push_str("\x1B[S"),
            "switch" if before.in_use == "main" => self.bytes_of_the_call.push_str("\x1B[?1049h"),
            "switch" => self.bytes_of_the_call.push_str("\x1B[?1049l"),
            "beginAPicture" => self.bytes_of_the_call.push_str("\x1B[?2026h"),
            "endThePicture" => self.bytes_of_the_call.push_str("\x1B[?2026l"),
            "giveTheHoldUp" => {
                self.end_the_call();
                self.terminal.end_the_picture();
            }
            "resize" => {
                self.end_the_call();
                let columns = if self.terminal.size().columns == NARROW {
                    WIDE
                } else {
                    NARROW
                };
                let size = Size {
                    columns,
                    rows: ROWS,
                };
                self.terminal.change_the_size(size).unwrap();
            }
            act => panic!("the replay has no act {act}"),
        }
    }

    fn read(&mut self, act: &Act, expected: &ModelCaller) -> Result<(), String> {
        self.end_the_call();
        let caller = self.callers.entry(act.caller.clone()).or_default();
        let read = self.terminal.read_the_screen(caller.number).unwrap();
        if caller.number.is_some_and(|number| read.number < number) {
            return Err(format!("the number fell to {}", read.number));
        }
        caller.number = Some(read.number);
        let given: BTreeSet<i32> = read
            .rows
            .iter()
            .map(|row| i32::from(row.place) + 1)
            .collect();
        for row in &read.rows {
            caller
                .rows
                .insert(i32::from(row.place) + 1, content_of(&row.row));
        }
        let given_in_the_model: BTreeSet<i32> =
            act.given.items.iter().map(|place| place.0).collect();
        let rows_in_the_model: BTreeMap<i32, Content> = expected
            .rows
            .pairs
            .iter()
            .map(|(place, content)| (place.0, content_in_the_model(content)))
            .collect();
        if given != given_in_the_model || caller.rows != rows_in_the_model {
            return Err(format!(
                "the model gives the rows {given_in_the_model:?} and leaves the caller with {rows_in_the_model:?}; the terminal gives {given:?} and leaves it with {:?}",
                caller.rows
            ));
        }
        Ok(())
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    let mut replayed = Replayed::new();
    for (index, pair) in states.windows(2).enumerate() {
        let act: Act = pair[1].read("last");
        if act.name == "read" {
            let mut callers: Map<String, ModelCaller> = pair[1].read("callers");
            callers.pairs.retain(|(name, _)| *name == act.caller);
            replayed
                .read(&act, &callers.pairs[0].1)
                .map_err(|difference| format!("step {}: {difference}", index + 1))?;
        } else {
            let terminals = (&pair[0].read("terminal"), &pair[1].read("terminal"));
            replayed.change(&act, terminals);
        }
    }
    Ok(())
}

#[test]
fn a_terminal_gives_each_caller_the_rows_that_the_model_gives() {
    CHANGED_ROWS.is_what_the_code_does(
        ("rowsToReplay", "step"),
        &[
            "begin",
            "write",
            "scroll",
            "switch",
            "resize",
            "beginAPicture",
            "endThePicture",
            "giveTheHoldUp",
            "read",
        ],
    );
}

#[test]
fn a_terminal_does_not_do_what_a_model_without_a_safeguard_does() {
    CHANGED_ROWS.is_not_what_the_code_does_in(&[
        "numberThatStaysAtAHold",
        "oneMarkForEveryCaller",
        "rowsThatAreNotPutAside",
    ]);
}
