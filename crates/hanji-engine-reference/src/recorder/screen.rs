use std::io::{self, Write};

use hanji_engine::terminal::{Failure, Kind, Rgb, Row, Size, Terminal, ViewerColors};

const END_OF_A_SCREEN: &[u8] = b"\x0C";
const TEXT: Rgb = Rgb {
    red: 0xE6,
    green: 0xE6,
    blue: 0xE6,
};
const BACKGROUND: Rgb = Rgb {
    red: 0x1E,
    green: 0x1E,
    blue: 0x1E,
};

pub struct Screen(Terminal);

impl Screen {
    pub fn new(size: Size) -> Result<Self, Failure> {
        let mut terminal = Terminal::new(size)?;
        terminal.set_the_colors_of_the_viewer(ViewerColors {
            text: Some(TEXT),
            background: Some(BACKGROUND),
        });
        Ok(Self(terminal))
    }

    pub fn replies_to(&mut self, output: &[u8]) -> Vec<u8> {
        self.0.take(output);
        self.0.take_the_replies()
    }

    pub fn show_in(&self, shown: &mut impl Write) -> io::Result<()> {
        for row in (0..self.0.size().rows).filter_map(|row| self.0.row(row)) {
            writeln!(shown, "{}", text_of(row))?;
        }
        shown.write_all(END_OF_A_SCREEN)?;
        shown.flush()
    }
}

fn text_of(row: &Row) -> String {
    let mut text = String::new();
    for (column, cell) in (0_u16..).zip(row.cells()) {
        match cell.kind() {
            Kind::Empty => text.push(' '),
            Kind::OneCell | Kind::FirstOfTwo => text.extend(row.points_at(column).as_slice()),
            Kind::SecondOfTwo => {}
        }
    }
    text.truncate(text.trim_end().len());
    text
}
