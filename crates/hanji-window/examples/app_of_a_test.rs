use std::env;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::Duration;

const FOLDER: &str = "HANJI_FOLDER_OF_THE_TEST";
const PAUSE: Duration = Duration::from_millis(5);

fn main() -> io::Result<()> {
    let folder = PathBuf::from(env::var_os(FOLDER).unwrap_or_default());
    let arguments: Vec<String> = env::args().skip(1).collect();
    fs::write(folder.join("arguments"), arguments.join(" "))?;
    fs::write(folder.join("process"), process::id().to_string())?;
    let told = File::create(folder.join("told"))?;
    let hearing = thread::spawn(move || keep_what_is_told(told));
    let mut written = 0;
    while !hearing.is_finished() && !folder.join("end").exists() {
        written += pass_on_the_orders(&folder.join("orders"), written)?;
        thread::sleep(PAUSE);
    }
    fs::write(folder.join("ended"), "")
}

fn keep_what_is_told(mut told: File) -> io::Result<u64> {
    io::copy(&mut io::stdin().lock(), &mut told)
}

fn pass_on_the_orders(orders: &Path, written: u64) -> io::Result<u64> {
    let mut orders = File::open(orders)?;
    orders.seek(SeekFrom::Start(written))?;
    let mut bytes = Vec::new();
    orders.read_to_end(&mut bytes)?;
    let mut to_the_window = io::stdout().lock();
    to_the_window.write_all(&bytes)?;
    to_the_window.flush()?;
    Ok(u64::try_from(bytes.len()).unwrap_or_default())
}
