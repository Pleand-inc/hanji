use std::env;
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::path::PathBuf;
use std::process::{self, ExitCode};
use std::thread;
use std::time::Duration;

fn beside(name: &str) -> io::Result<PathBuf> {
    Ok(env::current_exe()?.with_extension(name))
}

fn held_in(name: &str) -> io::Result<Option<Vec<u8>>> {
    match fs::read(beside(name)?) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
        Err(cause) => Err(cause),
    }
}

fn text_in(name: &str) -> io::Result<Option<String>> {
    held_in(name)?
        .map(String::from_utf8)
        .transpose()
        .map_err(io::Error::other)
}

#[cfg(unix)]
fn kills_itself() -> io::Result<()> {
    process::Command::new("/bin/kill")
        .args(["-KILL", &process::id().to_string()])
        .status()
        .map(drop)
}

fn does_as_told(status: &str) -> io::Result<u8> {
    let seconds = text_in("seconds")?.map_or(Ok(0), |text| text.parse());
    thread::sleep(Duration::from_secs(seconds.map_err(io::Error::other)?));
    io::stderr().write_all(&held_in("words")?.unwrap_or_default())?;
    io::stdout().write_all(&held_in("answer")?.unwrap_or_default())?;
    io::stdout().flush()?;
    #[cfg(unix)]
    if status == "killed" {
        kills_itself()?;
    }
    status.parse().map_err(io::Error::other)
}

fn asks_the_enclave_of_the_test(request: &[u8]) -> io::Result<u8> {
    let port = text_in("port")?.ok_or(ErrorKind::NotFound)?;
    let port = port.parse::<u16>().map_err(io::Error::other)?;
    let mut enclave = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
    enclave.write_all(request)?;
    enclave.shutdown(Shutdown::Write)?;
    io::copy(&mut enclave, &mut io::stdout())?;
    Ok(0)
}

fn act() -> io::Result<u8> {
    fs::write(beside("process")?, process::id().to_string())?;
    let mut request = Vec::new();
    io::stdin().read_to_end(&mut request)?;
    if let Some(status) = text_in("status")? {
        fs::write(beside("request")?, request)?;
        does_as_told(&status)
    } else {
        asks_the_enclave_of_the_test(&request)
    }
}

fn main() -> ExitCode {
    act().map_or(ExitCode::FAILURE, ExitCode::from)
}
