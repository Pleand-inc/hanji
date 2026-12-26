use std::env;
use std::fmt::{self, Display, Formatter};
use std::process::ExitCode;

use wasm_bindgen_cli_support::Bindgen;

const NAME_OF_THE_FILES: &str = "drawing";

enum Failure {
    PathsMissing,
    NotWritten(String),
}

impl Display for Failure {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::PathsMissing => {
                out.write_str("give the path of the module and that of the folder to write")
            }
            Self::NotWritten(cause) => write!(out, "the bindings were not written: {cause}"),
        }
    }
}

fn write_the_bindings() -> Result<(), Failure> {
    let mut paths = env::args().skip(1);
    let (Some(module), Some(folder)) = (paths.next(), paths.next()) else {
        return Err(Failure::PathsMissing);
    };
    Bindgen::new()
        .input_path(module)
        .out_name(NAME_OF_THE_FILES)
        .typescript(true)
        .web(true)
        .and_then(|bindings| bindings.generate(folder))
        .map_err(|cause| Failure::NotWritten(format!("{cause:#}")))
}

fn main() -> ExitCode {
    match write_the_bindings() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}
