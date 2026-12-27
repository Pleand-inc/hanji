#[cfg(unix)]
mod probe;

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    probe::main()
}

#[cfg(windows)]
fn main() {}
