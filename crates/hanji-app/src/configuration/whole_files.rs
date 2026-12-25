use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

const ENDING_OF_A_NEW_FILE: &str = ".hanji-new";

fn place_behind_the_links(path: &Path) -> io::Result<PathBuf> {
    match path.canonicalize() {
        Err(cause) if cause.kind() == ErrorKind::NotFound => {
            let folder = path.parent().unwrap_or(path);
            Ok(fs::read_link(path).map_or_else(|_| path.to_owned(), |target| folder.join(target)))
        }
        found => found,
    }
}

fn put_in_place((file, new): (&Path, &Path), text: &str) -> io::Result<()> {
    if file.exists() {
        OpenOptions::new().write(true).open(file)?;
        fs::copy(file, new)?;
    }
    let mut written = File::create(new)?;
    written.write_all(text.as_bytes())?;
    written.sync_all()?;
    fs::rename(new, file)
}

pub fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    let file = place_behind_the_links(path)?;
    let mut new = file.clone().into_os_string();
    new.push(ENDING_OF_A_NEW_FILE);
    let new = PathBuf::from(new);
    put_in_place((&file, &new), text).or_else(|cause| {
        if new.is_file() {
            fs::remove_file(&new)?;
        }
        Err(cause)
    })
}
