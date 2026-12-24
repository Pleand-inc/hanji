use std::fs::File;
use std::io::{self, Read};

const SOURCE: &str = "/dev/urandom";
const BYTES: usize = 32;

pub fn draw() -> io::Result<String> {
    let mut bytes = [0; BYTES];
    File::open(SOURCE)?.read_exact(&mut bytes)?;
    Ok(bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|digit| char::from_digit(u32::from(digit), 16))
        .collect())
}
