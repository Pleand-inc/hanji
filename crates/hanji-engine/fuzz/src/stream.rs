use hanji_engine::terminal::{Size, Terminal};
use hanji_engine_reference::conditions::broken_condition_of;
use hanji_engine_reference::pieces::Piece;

use crate::fault::{Fault, demand_alike, demand_unbroken};
use crate::input::stream_in;
use crate::taken::Taken;
use crate::told::first_part_that_differs;

pub fn take_a_stream(bytes: &[u8]) -> Result<(), Fault> {
    let stream = stream_in(bytes);
    let mut pair = Pair {
        in_parts: Terminal::new(stream.size).map_err(Fault::CallFailed)?,
        byte_by_byte: Terminal::new(stream.size).map_err(Fault::CallFailed)?,
    };
    for piece in &stream.pieces {
        match piece {
            Piece::Output(output) => pair.take(output)?,
            Piece::Size(size) => pair.change_the_size(*size)?,
        }
    }
    pair.compare()
}

struct Pair {
    in_parts: Terminal,
    byte_by_byte: Terminal,
}

impl Pair {
    fn take(&mut self, output: &[u8]) -> Result<(), Fault> {
        self.in_parts.take(output);
        for byte in output {
            self.byte_by_byte.take(&[*byte]);
        }
        self.check_the_conditions()?;
        let taken = Taken::from(&mut self.in_parts);
        demand_unbroken(taken.broken_condition())?;
        demand_alike(taken.first_part_that_differs(&Taken::from(&mut self.byte_by_byte)))
    }

    fn change_the_size(&mut self, size: Size) -> Result<(), Fault> {
        for terminal in [&mut self.in_parts, &mut self.byte_by_byte] {
            terminal.change_the_size(size).map_err(Fault::CallFailed)?;
        }
        self.check_the_conditions()
    }

    fn check_the_conditions(&self) -> Result<(), Fault> {
        demand_unbroken(broken_condition_of(&self.in_parts))?;
        demand_unbroken(broken_condition_of(&self.byte_by_byte))
    }

    fn compare(&self) -> Result<(), Fault> {
        demand_alike(
            first_part_that_differs(&self.in_parts, &self.byte_by_byte)
                .map_err(Fault::CallFailed)?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::take_a_stream;
    use std::fs;
    use std::path::Path;

    #[test]
    fn each_seed_passes() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/stream");
        for entry in fs::read_dir(folder).unwrap() {
            let file = entry.unwrap().path();
            if let Err(fault) = take_a_stream(&fs::read(&file).unwrap()) {
                panic!("{}: {fault}", file.display());
            }
        }
    }

    #[test]
    fn a_size_can_change_inside_a_sequence_and_inside_a_character() {
        for stream in [
            b"\x08\x02ab\x1B[3\xFF\x04\x011mc".as_slice(),
            b"\x08\x02ab\xED\x95\xFF\x04\x01\x9Cc",
            b"\x08\x02ab\xFF",
        ] {
            assert!(take_a_stream(stream).is_ok(), "{}", stream.escape_ascii());
        }
    }
}
