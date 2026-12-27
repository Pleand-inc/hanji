#![cfg_attr(windows, windows_subsystem = "windows")]

use std::env;
use std::process::ExitCode;

const VERSION: &str = "--version";
const COMMIT_OF_A_BUILD_WITHOUT_ONE: &str = "unbuilt";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.first().is_some_and(|word| word == VERSION) {
        #[cfg(windows)]
        hanji_window::windows::write_to_the_console_that_started_it();
        println!("{}", line_of_the_version());
        return ExitCode::SUCCESS;
    }
    match serve(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("hanji: {failure}");
            ExitCode::FAILURE
        }
    }
}

fn line_of_the_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let commit = option_env!("HANJI_COMMIT").unwrap_or(COMMIT_OF_A_BUILD_WITHOUT_ONE);
    format!("hanji {version} {commit}")
}

#[cfg(windows)]
use hanji_window::windows::serve;

#[cfg(not(windows))]
fn serve(_: &[String]) -> Result<(), &'static str> {
    Err("this is the window program of Windows, and it runs on no other system")
}
