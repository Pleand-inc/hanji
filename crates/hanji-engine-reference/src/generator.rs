use hanji_engine::terminal::Size;

use crate::draws::Draws;
use crate::pieces::{Piece, Stream};

const SMALLEST: Size = Size {
    columns: 2,
    rows: 1,
};
const RANGE_OF_THE_COLUMNS: u8 = 39;
const RANGE_OF_THE_ROWS: u8 = 12;

const TEXTS: [&str; 16] = [
    "a",
    "the words of a line ",
    "_q_x_",
    "한글",
    "\u{1112}\u{1161}\u{11AB}",
    "e\u{301}",
    "\u{1F9D1}\u{200D}\u{1F33E}",
    "\u{2764}\u{FE0F}",
    "\u{231A}\u{FE0E}",
    "\u{1F1F0}\u{1F1F7}",
    "\u{2E3B}",
    "\u{301}",
    "\u{0915}\u{094D}\u{0937}",
    "0123456789",
    "\u{FFFD}",
    "界面",
];
const CONTROLS: [&str; 9] = [
    "\x07", "\x08", "\t", "\n", "\x0B", "\x0C", "\r", "\x0E", "\x0F",
];
const ESCAPES: [&str; 14] = [
    "\x1B7", "\x1B8", "\x1BD", "\x1BE", "\x1BH", "\x1BM", "\x1B=", "\x1B>", "\x1B(0", "\x1B(B",
    "\x1B)0", "\x1B)B", "\x1B[s", "\x1B[u",
];
const COUNTED_BY_COLUMNS: [char; 11] = ['@', 'C', 'D', 'G', 'I', 'P', 'X', 'Z', 'a', '`', 'b'];
const COUNTED_BY_ROWS: [char; 10] = ['A', 'B', 'E', 'F', 'L', 'M', 'S', 'T', 'd', 'e'];
const ERASURES: [&str; 11] = [
    "\x1B[J", "\x1B[1J", "\x1B[2J", "\x1B[3J", "\x1B[K", "\x1B[1K", "\x1B[2K", "\x1B[g", "\x1B[3g",
    "\x1B[!p", "\x1Bc",
];
const PRIVATE_MODES: [u16; 19] = [
    1, 6, 7, 12, 25, 47, 66, 1000, 1002, 1003, 1004, 1006, 1007, 1047, 1048, 1049, 2004, 2026, 2027,
];
const LOOKS: [&str; 16] = [
    "",
    "0",
    "1",
    "2",
    "3",
    "4",
    "4:3",
    "5",
    "7",
    "9",
    "22",
    "31",
    "44",
    "38;5;200",
    "48;2;1;2;3",
    "58:2::4:5:6",
];
const STRINGS: [&str; 10] = [
    "\x1B]0;title\x07",
    "\x1B]2;제목\x1B\\",
    "\x1B]7;file://example.com/tmp\x1B\\",
    "\x1B]8;;https://example.com\x1B\\",
    "\x1B]8;;\x1B\\",
    "\x1B]133;A\x1B\\",
    "\x1B[?1049l\x1B]133;C\x1B\\",
    "\x1B]133;D;0\x1B\\",
    "\x1B]52;c;aGk=\x1B\\",
    "\x1B]2;cut\x18",
];
const KEYBOARD: [&str; 6] = [
    "\x1B[>1u",
    "\x1B[>5u",
    "\x1B[<u",
    "\x1B[<9u",
    "\x1B[=3;1u",
    "\x1B[=8;2u",
];

#[must_use]
pub fn stream_driven_by(bytes: &[u8]) -> Stream {
    let mut writer = Writer::new(Draws::from(bytes));
    while !writer.draws.are_spent() {
        writer.write_one();
    }
    writer.end()
}

struct Writer {
    draws: Draws,
    first_size: Size,
    size: Size,
    output: String,
    pieces: Vec<Piece>,
}

impl Writer {
    fn new(mut draws: Draws) -> Self {
        let size = size_drawn_from(&mut draws);
        Self {
            draws,
            first_size: size,
            size,
            output: String::new(),
            pieces: Vec::new(),
        }
    }

    fn write_one(&mut self) {
        match self.draws.below(32) {
            0..=8 => self.write_one_of(&TEXTS),
            9 | 10 => self.fill_the_row(),
            11..=13 => self.write_one_of(&CONTROLS),
            14 | 15 => self.write_one_of(&ESCAPES),
            16..=18 => self.write_a_count_of_columns(),
            19 | 20 => self.write_a_count_of_rows(),
            21 => self.write_a_place('H'),
            22 => self.write_a_place('r'),
            23 | 24 => self.write_one_of(&ERASURES),
            25 => self.write_a_mode(),
            26 | 27 => self.write_a_look(),
            28 => self.write_one_of(&STRINGS),
            29 => self.write_one_of(&KEYBOARD),
            30 => self.write_a_switch_of_the_insertion(),
            _ => self.change_the_size(),
        }
    }

    fn write_one_of(&mut self, texts: &[&str]) {
        let text = self.draws.one_of(texts);
        self.write(text);
    }

    fn write(&mut self, text: &str) {
        self.output.push_str(text);
    }

    fn fill_the_row(&mut self) {
        let letters = "abcdefghijklmnopqrstuvwxyz".chars().cycle();
        self.output
            .extend(letters.take(usize::from(self.size.columns)));
    }

    fn number_near(&mut self, last: u16) -> u16 {
        match self.draws.below(6) {
            0 => 0,
            1 => 1,
            2 => last,
            3 => last + 1,
            4 => last + 2,
            _ => u16::from(self.draws.below(u8::try_from(last).unwrap_or(u8::MAX))) + 1,
        }
    }

    fn write_a_count_of_columns(&mut self) {
        let last = self.draws.one_of(&COUNTED_BY_COLUMNS);
        let count = self.number_near(self.size.columns);
        self.write(&format!("\x1B[{count}{last}"));
    }

    fn write_a_count_of_rows(&mut self) {
        let last = self.draws.one_of(&COUNTED_BY_ROWS);
        let count = self.number_near(self.size.rows);
        self.write(&format!("\x1B[{count}{last}"));
    }

    fn write_a_place(&mut self, last: char) {
        let first = self.number_near(self.size.rows);
        let second = self.number_near(if last == 'r' {
            self.size.rows
        } else {
            self.size.columns
        });
        self.write(&format!("\x1B[{first};{second}{last}"));
    }

    fn write_a_mode(&mut self) {
        let mode = self.draws.one_of(&PRIVATE_MODES);
        let last = self.draws.one_of(&['h', 'l']);
        self.write(&format!("\x1B[?{mode}{last}"));
    }

    fn write_a_look(&mut self) {
        let look = self.draws.one_of(&LOOKS);
        self.write(&format!("\x1B[{look}m"));
    }

    fn write_a_switch_of_the_insertion(&mut self) {
        self.write_one_of(&["\x1B[4h", "\x1B[4l"]);
    }

    fn change_the_size(&mut self) {
        let row = self.size.rows;
        self.write(&format!("\x1B[?6l\x1B[{row};1H"));
        self.write_one_of(&["", "$ ", "a line that is longer than most of the rows"]);
        self.put_the_output_down();
        self.size = size_drawn_from(&mut self.draws);
        self.pieces.push(Piece::Size(self.size));
    }

    fn put_the_output_down(&mut self) {
        let output = std::mem::take(&mut self.output);
        self.pieces.push(Piece::Output(output.into_bytes()));
    }

    fn end(mut self) -> Stream {
        self.put_the_output_down();
        Stream {
            size: self.first_size,
            pieces: self.pieces,
        }
    }
}

fn size_drawn_from(draws: &mut Draws) -> Size {
    Size {
        columns: SMALLEST.columns + u16::from(draws.below(RANGE_OF_THE_COLUMNS)),
        rows: SMALLEST.rows + u16::from(draws.below(RANGE_OF_THE_ROWS)),
    }
}

#[cfg(test)]
mod tests {
    use super::stream_driven_by;
    use crate::draws::bytes_of_the_seed;
    use crate::known::is_named_by_the_spec;
    use crate::pieces::Piece;
    use crate::steps::Divider;

    #[test]
    fn a_stream_holds_only_sequences_that_the_spec_names() {
        for seed in 0..200 {
            let stream = stream_driven_by(&bytes_of_the_seed(seed, 400));
            let mut divider = Divider::default();
            for piece in stream.pieces {
                if let Piece::Output(output) = piece {
                    let steps = divider.steps_in(&output);
                    assert!(steps.iter().all(is_named_by_the_spec));
                    assert_eq!(divider.bytes_that_wait(), 0);
                }
            }
        }
    }

    #[test]
    fn the_size_changes_while_the_cursor_was_put_into_the_last_row() {
        let stream = stream_driven_by(&bytes_of_the_seed(3, 2_000));
        assert!(stream.changes_the_size());
        let mut rows = stream.size.rows;
        for pair in stream.pieces.windows(2) {
            match pair {
                [Piece::Output(output), Piece::Size(size)] => {
                    let text = String::from_utf8_lossy(output).into_owned();
                    assert!(text.contains(&format!("\x1B[?6l\x1B[{rows};1H")));
                    rows = size.rows;
                }
                [Piece::Size(_), Piece::Output(_)] => {}
                _ => panic!("two pieces of one kind stand beside each other"),
            }
        }
    }
}
