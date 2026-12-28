#![cfg(test)]

use std::env;
use std::io::{self, Write};

use winsafe::{HSTD, co};

const PRINTS_WHAT_IT_READS: &str = "prints-what-it-reads";
const ASKS_FOR_THE_MOUSE: &str = "\x1b[?1000h\x1b[?1006h";
const ESCAPE: u8 = 0x1B;
const BYTES_READ_AT_ONCE: usize = 256;

pub fn line_that_runs_it_in_a_tab() -> String {
    let own = env::current_exe().unwrap();
    let path = own.to_str().unwrap().replace('\\', "\\\\");
    format!(
        "set new-tab-command \"{path}\" --exact three_programs::program::prints_what_it_reads \
         --ignored --nocapture"
    )
}

pub fn is_ready(row: &str) -> bool {
    row == PRINTS_WHAT_IT_READS
}

fn printed(byte: u8) -> String {
    match byte {
        ESCAPE => format!("\n<{byte}>"),
        b' '..=b'~' => char::from(byte).to_string(),
        _ => format!("<{byte}>"),
    }
}

#[test]
#[ignore = "another test runs it in a tab"]
fn prints_what_it_reads() {
    let output = HSTD::GetStdHandle(co::STD_HANDLE::OUTPUT).unwrap();
    let writes_sequences = co::CONSOLE::ENABLE_PROCESSED_OUTPUT
        | co::CONSOLE::ENABLE_WRAP_AT_EOL_OUTPUT
        | co::CONSOLE::ENABLE_VIRTUAL_TERMINAL_PROCESSING;
    output.SetConsoleMode(writes_sequences).unwrap();
    let input = HSTD::GetStdHandle(co::STD_HANDLE::INPUT).unwrap();
    let reads_each_byte = co::CONSOLE::ENABLE_VIRTUAL_TERMINAL_INPUT;
    input.SetConsoleMode(reads_each_byte).unwrap();

    println!("{ASKS_FOR_THE_MOUSE}\n{PRINTS_WHAT_IT_READS}");
    let mut bytes = [0; BYTES_READ_AT_ONCE];
    while let Ok(count @ 1..) = input.ReadFile(&mut bytes) {
        let read = &bytes[..usize::try_from(count).unwrap()];
        print!("{}", read.iter().copied().map(printed).collect::<String>());
        io::stdout().flush().unwrap();
    }
}
