#[cfg(unix)]
mod holder_of_a_test;

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    holder_of_a_test::main()
}

#[cfg(windows)]
fn main() {}
