#![cfg_attr(windows, windows_subsystem = "windows")]

use std::env;
use std::process::ExitCode;

use hanji_window::version::line_of_the_version_of;

const VERSION: &str = "--version";
#[cfg(windows)]
const START_THE_HOLDER: &str = "--start-the-holder";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.first().is_some_and(|word| word == VERSION) {
        #[cfg(windows)]
        hanji_window::windows::write_to_the_console_that_started_it();
        println!("{}", line_of_the_version_of("hanji"));
        return ExitCode::SUCCESS;
    }
    #[cfg(windows)]
    if arguments
        .first()
        .is_some_and(|word| word == START_THE_HOLDER)
    {
        return hanji_window::windows::let_the_app_start_the_holder(START_THE_HOLDER);
    }
    match serve(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("hanji: {failure}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
use hanji_window::windows::serve;

#[cfg(not(windows))]
fn serve(_: &[String]) -> Result<(), &'static str> {
    Err("this is the window program of Windows, and it runs on no other system")
}
