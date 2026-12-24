use hanji_engine::terminal::{Failure, Size, Terminal};
use hanji_engine_reference::conditions::broken_condition_of;

use crate::fault::{Fault, demand_unbroken};
use crate::taken::Taken;

const SIZES_AFTER_THE_READ: [Size; 2] = [
    Size {
        columns: 2,
        rows: 1,
    },
    Size {
        columns: 40,
        rows: 12,
    },
];

const OUTPUT_AFTER_THE_READ: &str = concat!(
    "\x1B\\e\u{301}\u{D55C}\u{1F9D1}\u{200D}\u{1F680}\r\n\t\x1B[3b",
    "\x1B[31;4mred\x1B[K\x1B[J\x1B[2@\x1B[P\x1B[X\x1B[L\x1B[M\x1B[S\x1B[T",
    "\x1B]8;;https://example.com\x1B\\link\x1B]8;;\x1B\\",
    "\x1B]2;title\x1B\\\x1B]52;c;7ZWc\x1B\\\x1B]7501;state=working\x1B\\",
    "\x1B7\x1B[?2026h\x1B[?1049h\x1B[>1u\x1B[Halternate\n\n\x1B[<u\x1B[?1049l\x1B[?2026l\x1B8",
    "\x1B[c\x1B[6n\x1B[18t\x1B[?u\x1B[?7$p\x1B[1;2r\n\n\x1B[r\x1B[!p",
    "\x1B]133;A\x1B\\$ \x1B]133;C\x1B\\x\x1B]133;D\x1B\\"
);

const SIZE_OF_A_BEGINNING: Size = Size {
    columns: 8,
    rows: 3,
};

const OUTPUT_BEFORE_A_BEGINNING: [(&str, &[u8]); 9] = [
    ("new", b""),
    (
        "history",
        b"one\r\na line that is wrapped\r\n1\r\n2\r\n3\r\n4",
    ),
    (
        "looks-and-links",
        b"\x1B[31;1ma\x1B[48;2;1;2;3mb\x1B]8;id=a;https://example.com\x1B\\c\r\n\r\n\r\n",
    ),
    (
        "characters",
        b"e\xCC\x81 \xED\x95\x9C \xF0\x9F\xA7\x91\xE2\x80\x8D\xF0\x9F\x9A\x80",
    ),
    (
        "alternate-screen",
        b"main\x1B[>1u\x1B[?1049h\x1B[>5ualternate\x1B[2;3r\x1B[?1000;2004h",
    ),
    ("held-picture", b"before\x1B[?2026h\x1B[2Jafter\r\n\r\n\r\n"),
    (
        "told",
        b"\x1B]2;title\x07\x1B]7;file://host/folder\x07\x1B]52;c;7ZWc\x07\x07\x1B[c\
        \x1B]7501;state=working:id=a:progress=40\x1B\\\x1B]133;C\x07",
    ),
    ("inside-a-string", b"a\x1B]2;tit"),
    ("inside-a-character", b"a\xF0\x9F\xA7"),
];

pub struct Beginning {
    pub name: &'static str,
    pub state: Vec<u8>,
}

pub fn beginnings() -> Result<Vec<Beginning>, Failure> {
    OUTPUT_BEFORE_A_BEGINNING
        .into_iter()
        .map(|(name, output)| {
            let mut terminal = Terminal::new(SIZE_OF_A_BEGINNING)?;
            terminal.take(output);
            Ok(Beginning {
                name,
                state: terminal.write_the_state()?,
            })
        })
        .collect()
}

pub fn take_a_state(state: &[u8]) -> Result<(), Fault> {
    let mut terminal = match Terminal::read_the_state(state) {
        Ok(terminal) => terminal,
        Err(Failure::StateNotRead | Failure::NoMemory(_)) => return Ok(()),
        Err(cause @ (Failure::SizeRefused | Failure::HistoryChanged(_))) => {
            return Err(Fault::CallFailed(cause));
        }
    };
    demand_unbroken(broken_condition_of(&terminal))?;
    answer_each_read(&terminal).map_err(Fault::CallFailed)?;
    demand_unbroken(Taken::from(&mut terminal).passed_limit())?;
    for size in SIZES_AFTER_THE_READ {
        terminal.take(OUTPUT_AFTER_THE_READ.as_bytes());
        demand_unbroken(broken_condition_of(&terminal))?;
        demand_unbroken(Taken::from(&mut terminal).broken_condition())?;
        terminal.change_the_size(size).map_err(Fault::CallFailed)?;
        demand_unbroken(broken_condition_of(&terminal))?;
    }
    Ok(())
}

fn answer_each_read(terminal: &Terminal) -> Result<(), Failure> {
    let screen = terminal.read_the_screen(None)?;
    terminal.read_the_history(screen.numbering, &(0..u64::MAX))?;
    terminal.rows_of_the_history(0, usize::MAX)?;
    Terminal::read_the_state(&terminal.write_the_state()?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{beginnings, take_a_state};
    use hanji_engine::terminal::Terminal;
    use std::fs;
    use std::path::Path;

    #[test]
    fn the_engine_reads_each_seed() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/state");
        let refused = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|file| Terminal::read_the_state(&fs::read(file).unwrap()).is_err())
            .map(|file| file.file_name().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert!(refused.is_empty(), "{refused:?}");
    }

    #[test]
    fn each_beginning_is_a_state_that_is_read() {
        for beginning in beginnings().unwrap() {
            assert!(
                Terminal::read_the_state(&beginning.state).is_ok(),
                "{}",
                beginning.name
            );
            if let Err(fault) = take_a_state(&beginning.state) {
                panic!("{}: {fault}", beginning.name);
            }
        }
    }

    #[test]
    fn a_beginning_with_one_byte_changed_passes() {
        for beginning in beginnings().unwrap() {
            for place in 0..beginning.state.len() {
                for change in [1, 0x80, 0xFF] {
                    let mut state = beginning.state.clone();
                    state[place] ^= change;
                    if let Err(fault) = take_a_state(&state) {
                        panic!("{} at {place}: {fault}", beginning.name);
                    }
                }
            }
        }
    }

    #[test]
    fn bytes_that_are_no_state_pass() {
        for bytes in [b"".as_slice(), b"\x1B[1mtext", &[0xFF; 64]] {
            assert!(take_a_state(bytes).is_ok());
        }
    }
}
