#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    match hanji_engine_reference::written_state::measure_the_written_state() {
        Ok(measured) => {
            print!("{}", measured.text);
            if measured.holds {
                std::process::ExitCode::SUCCESS
            } else {
                std::process::ExitCode::FAILURE
            }
        }
        Err(failure) => {
            eprintln!("state: {failure}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("state: the measurements of this crate run on macOS alone");
    std::process::ExitCode::from(2)
}
