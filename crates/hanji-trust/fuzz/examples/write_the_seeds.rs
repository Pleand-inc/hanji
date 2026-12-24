use std::path::Path;
use std::process::ExitCode;
use std::{fmt, fs, io};

use hanji_trust::bytes::Unreadable;
use hanji_trust_fuzz::beginning::Beginning;
use hanji_trust_fuzz::{card, statement};

enum Failure {
    NoBeginning(Unreadable),
    NotWritten(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoBeginning(cause) => write!(out, "a seed was not made: {cause}"),
            Self::NotWritten(cause) => write!(out, "a seed was not written: {cause}"),
        }
    }
}

fn main() -> ExitCode {
    match write_the_seeds() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn write_the_seeds() -> Result<(), Failure> {
    let seeds = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds");
    let of_a_card = card::beginnings().map_err(Failure::NoBeginning)?;
    let of_a_statement = statement::beginnings().map_err(Failure::NoBeginning)?;
    write_into(&seeds.join("card"), &of_a_card).map_err(Failure::NotWritten)?;
    write_into(&seeds.join("statement"), &of_a_statement).map_err(Failure::NotWritten)
}

fn write_into(folder: &Path, beginnings: &[Beginning]) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    for beginning in beginnings {
        fs::write(folder.join(beginning.name), &beginning.bytes)?;
    }
    println!("{} seeds in {}", beginnings.len(), folder.display());
    Ok(())
}
