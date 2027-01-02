use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const PICTURE: &[u8] = include_bytes!("../hanji.png");
pub const FILE_OF_THE_PICTURE: &str = "hanji.png";

pub fn put_into(folder: &Path) -> io::Result<PathBuf> {
    let file = folder.join(FILE_OF_THE_PICTURE);
    let holds_it_already = fs::read(&file).is_ok_and(|held| held == PICTURE);
    if !holds_it_already {
        fs::create_dir_all(folder)?;
        fs::write(&file, PICTURE)?;
    }
    Ok(file)
}
