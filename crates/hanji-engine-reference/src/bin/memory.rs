#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    match hanji_engine_reference::memory::measure_the_memory(&arguments) {
        Ok(measured) => {
            print!("{}", measured.text);
            if measured.holds {
                std::process::ExitCode::SUCCESS
            } else {
                std::process::ExitCode::FAILURE
            }
        }
        Err(failure) => {
            eprintln!("memory: {failure}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("memory: the reference is published for macOS alone");
    std::process::ExitCode::from(2)
}
