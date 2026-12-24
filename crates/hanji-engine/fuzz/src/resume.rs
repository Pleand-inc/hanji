use hanji_engine::terminal::{Size, Terminal};
use hanji_engine_reference::conditions::broken_condition_of;
use hanji_engine_reference::pieces::Piece;

use crate::fault::{Fault, demand_alike, demand_unbroken};
use crate::input::stream_in;
use crate::taken::Taken;
use crate::told::{first_number_that_differs, first_part_that_differs};

const BYTES_OF_THE_PLACE: usize = 2;

pub fn resume_a_stream(bytes: &[u8]) -> Result<(), Fault> {
    let (place, rest) = bytes.split_at(bytes.len().min(BYTES_OF_THE_PLACE));
    let stream = stream_in(rest);
    let bytes_of_the_output = stream
        .pieces
        .iter()
        .map(|piece| match piece {
            Piece::Output(output) => output.len(),
            Piece::Size(_) => 0,
        })
        .sum::<usize>();
    let mut resumed = Resumed {
        first: Terminal::new(stream.size).map_err(Fault::CallFailed)?,
        read: None,
        bytes_before_the_cut: number_in(place) % (bytes_of_the_output + 1),
    };
    for piece in &stream.pieces {
        match piece {
            Piece::Output(output) => resumed.take(output)?,
            Piece::Size(size) => resumed.change_the_size(*size)?,
        }
    }
    resumed.compare()
}

fn number_in(place: &[u8]) -> usize {
    place
        .iter()
        .rev()
        .fold(0, |number, byte| number * 256 + usize::from(*byte))
}

struct ReadTerminal {
    terminal: Terminal,
    number_at_the_cut: u64,
}

struct Resumed {
    first: Terminal,
    read: Option<ReadTerminal>,
    bytes_before_the_cut: usize,
}

impl Resumed {
    fn take(&mut self, output: &[u8]) -> Result<(), Fault> {
        if let Some(read) = &mut self.read {
            self.first.take(output);
            read.terminal.take(output);
            return Ok(());
        }
        if let Some(left) = self
            .bytes_before_the_cut
            .checked_sub(output.len())
            .filter(|left| *left > 0)
        {
            self.first.take(output);
            self.bytes_before_the_cut = left;
            return Ok(());
        }
        let (before, after) = output.split_at(self.bytes_before_the_cut);
        self.first.take(before);
        self.write_and_read()?;
        self.compare()?;
        self.take(after)
    }

    fn write_and_read(&mut self) -> Result<(), Fault> {
        let state = self.first.write_the_state().map_err(Fault::CallFailed)?;
        let number_at_the_cut = self
            .first
            .read_the_screen(None)
            .map_err(Fault::CallFailed)?
            .number;
        self.read = Some(ReadTerminal {
            terminal: Terminal::read_the_state(&state).map_err(Fault::CallFailed)?,
            number_at_the_cut,
        });
        Ok(())
    }

    fn change_the_size(&mut self, size: Size) -> Result<(), Fault> {
        self.first
            .change_the_size(size)
            .map_err(Fault::CallFailed)?;
        if let Some(read) = &mut self.read {
            read.terminal
                .change_the_size(size)
                .map_err(Fault::CallFailed)?;
        }
        Ok(())
    }

    fn compare(&mut self) -> Result<(), Fault> {
        let Some(read) = &mut self.read else {
            return Err(Fault::NotAlike("the cut, which was not reached"));
        };
        demand_unbroken(broken_condition_of(&read.terminal))?;
        demand_alike(
            first_part_that_differs(&self.first, &read.terminal).map_err(Fault::CallFailed)?,
        )?;
        demand_alike(
            first_number_that_differs(&self.first, &read.terminal, read.number_at_the_cut)
                .map_err(Fault::CallFailed)?,
        )?;
        let taken = Taken::from(&mut self.first);
        demand_alike(taken.first_part_that_differs(&Taken::from(&mut read.terminal)))
    }
}

#[cfg(test)]
mod tests {
    use super::{number_in, resume_a_stream};
    use std::fs;
    use std::path::Path;

    const STREAM: &str = concat!(
        "\u{8}\u{2}",
        "\x1B]2;title\x07\x1B[31mred\x1B[m \u{D55C} e\u{301} \u{1F9D1}\u{200D}\u{1F680}\r\n",
        "\x1B]8;;https://example.com\x1B\\link\x1B]8;;\x1B\\\x1B[c\x07\r\n",
        "\x1B[?1049h\x1B[>5u\x1B[?2026halternate\x1B[2J\x1B[?2026l\x1B[?1049l",
        "\x1B]52;c;7ZWc\x1B\\\x1B]7501;state=working\x1B\\end"
    );

    #[test]
    fn the_place_of_the_cut_is_a_number_of_two_bytes() {
        assert_eq!(number_in(&[]), 0);
        assert_eq!(number_in(&[7]), 7);
        assert_eq!(number_in(&[1, 2]), 513);
    }

    #[test]
    fn a_stream_goes_on_wherever_it_is_cut() {
        for place in 0..u16::try_from(STREAM.len()).unwrap() {
            for change_of_the_size in ["", "\u{4}\u{1}after the change"] {
                let mut input = place.to_le_bytes().to_vec();
                input.extend(STREAM.as_bytes());
                if !change_of_the_size.is_empty() {
                    input.push(0xFF);
                    input.extend(change_of_the_size.as_bytes());
                }
                if let Err(fault) = resume_a_stream(&input) {
                    panic!("{place}: {fault}");
                }
            }
        }
    }

    #[test]
    fn each_seed_passes() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/stream");
        for entry in fs::read_dir(folder).unwrap() {
            let file = entry.unwrap().path();
            if let Err(fault) = resume_a_stream(&fs::read(&file).unwrap()) {
                panic!("{}: {fault}", file.display());
            }
        }
    }
}
