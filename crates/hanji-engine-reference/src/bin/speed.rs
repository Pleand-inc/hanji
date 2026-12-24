#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    match hanji_engine_reference::speed::measure_the_speed() {
        Ok(measured) => {
            print!("{}", measured.text);
            if measured.holds {
                std::process::ExitCode::SUCCESS
            } else {
                std::process::ExitCode::FAILURE
            }
        }
        Err(failure) => {
            eprintln!("speed: {failure}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("speed: the reference is published for macOS alone");
    std::process::ExitCode::from(2)
}
