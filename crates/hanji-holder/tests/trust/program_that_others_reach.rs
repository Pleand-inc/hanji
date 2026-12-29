#[cfg(unix)]
mod holder_that_others_reach;

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    holder_that_others_reach::main()
}

#[cfg(windows)]
fn main() {}
