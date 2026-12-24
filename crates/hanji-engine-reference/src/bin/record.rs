use std::env;
use std::process::ExitCode;

use hanji_engine_reference::recorder::{Order, become_the_program, record};

fn main() -> ExitCode {
    let done = Order::in_words(env::args_os().skip(1)).and_then(|order| match order {
        Order::Record(wanted) => record(&wanted),
        Order::BecomeTheProgram(command) => Err(become_the_program(&command)),
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("record: {failure}");
            ExitCode::FAILURE
        }
    }
}
