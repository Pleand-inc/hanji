use std::path::Path;
use std::process::ExitCode;
use std::{fs, io};

use hanji_engine_fuzz::state::{Beginning, beginnings};

fn main() -> ExitCode {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/state");
    let beginnings = match beginnings() {
        Ok(beginnings) => beginnings,
        Err(failure) => {
            eprintln!("no state was written: {failure}");
            return ExitCode::FAILURE;
        }
    };
    match write_into(&folder, &beginnings) {
        Ok(()) => {
            println!("{} states in {}", beginnings.len(), folder.display());
            ExitCode::SUCCESS
        }
        Err(cause) => {
            eprintln!("{} was not written: {cause}", folder.display());
            ExitCode::FAILURE
        }
    }
}

fn write_into(folder: &Path, beginnings: &[Beginning]) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    for beginning in beginnings {
        fs::write(folder.join(beginning.name), &beginning.state)?;
    }
    Ok(())
}
