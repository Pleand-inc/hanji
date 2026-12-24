#![cfg(test)]

use hanji_engine::terminal::{Kind, Look, Points, Row, Terminal};

#[derive(PartialEq, Eq, Debug)]
pub struct WrittenCell {
    pub kind: Kind,
    pub points: Points,
    pub look: Look,
    pub address: Option<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct WrittenRow {
    pub number: u64,
    pub cells: Vec<WrittenCell>,
    pub ends_softly: bool,
}

#[derive(PartialEq, Eq, Debug)]
pub struct Reading {
    pub screen: Vec<WrittenRow>,
    pub present_rows: Vec<WrittenRow>,
    pub history: Vec<WrittenRow>,
    pub told: String,
    pub numbers_of_the_calls: String,
}

fn written(terminal: &Terminal, number: u64, row: &Row) -> WrittenRow {
    WrittenRow {
        number,
        cells: (0..)
            .zip(row.cells())
            .map(|(column, cell)| WrittenCell {
                kind: cell.kind(),
                points: row.points_at(column),
                look: terminal.look(cell.look()),
                address: row
                    .link_at(column)
                    .and_then(|link| terminal.address_of_the_link(link))
                    .map(ToOwned::to_owned),
            })
            .collect(),
        ends_softly: row.ends_softly(),
    }
}

pub fn reading_of(terminal: &Terminal) -> Reading {
    let screen = terminal.read_the_screen(None).unwrap();
    let history = terminal
        .read_the_history(screen.numbering, &(0..u64::MAX))
        .unwrap();
    let told = [
        format!("{:?}", (screen.size, screen.screen_in_use)),
        format!("{:?}", (screen.cursor, screen.cursor_look)),
        format!("{:?}", (screen.input_modes, screen.keyboard_flags)),
        format!("{:?}", (screen.numbering, screen.number_of_the_first_row)),
        format!("{:?}", (terminal.cursor(), terminal.is_a_wrap_pending())),
        format!("{:?}", (terminal.margins(), terminal.screen_in_use())),
        format!("{:?}", (terminal.title(), terminal.directory())),
        format!("{:?}", terminal.status_records()),
        format!("{:?}", terminal.number_of_the_held_picture().is_some()),
        format!("{:?}", terminal.count_of_lines_of_the_history()),
        format!("{:?}", terminal.bytes_of_the_history()),
        format!("{:?}", terminal.lacked_memory()),
    ]
    .join("\n");
    Reading {
        screen: screen
            .rows
            .iter()
            .map(|row| written(terminal, u64::from(row.place), &row.row))
            .collect(),
        present_rows: (0..terminal.size().rows)
            .map(|row| written(terminal, u64::from(row), terminal.row(row).unwrap()))
            .collect(),
        history: (history.number_of_the_first_row..)
            .zip(&history.rows)
            .map(|(number, row)| written(terminal, number, row))
            .collect(),
        told,
        numbers_of_the_calls: format!(
            "{:?}",
            (screen.number, terminal.number_of_the_held_picture())
        ),
    }
}
