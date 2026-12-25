use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

const NAME_OF_THE_FILE: &str = "folders";
const MOST_FOLDERS: usize = 10;
const OF_THE_HOME: &str = "~/";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UsedFolders {
    path: PathBuf,
    home: PathBuf,
    last_first: Vec<String>,
}

fn written_in(path: &Path) -> io::Result<Vec<String>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::from),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(cause) => Err(cause),
    }
}

#[must_use]
pub fn named_from_the_home(folder: &str, home: &Path) -> String {
    if let Some(below) = folder.strip_prefix(OF_THE_HOME) {
        return format!("{OF_THE_HOME}{}", below.trim_end_matches('/'));
    }
    if let Ok(below) = Path::new(folder).strip_prefix(home) {
        return format!("{OF_THE_HOME}{}", below.display());
    }
    let without_the_end = folder.trim_end_matches('/');
    if without_the_end.is_empty() {
        folder.to_owned()
    } else {
        without_the_end.to_owned()
    }
}

#[must_use]
pub fn path_of(folder: &str, home: &Path) -> PathBuf {
    folder
        .strip_prefix(OF_THE_HOME)
        .map_or_else(|| PathBuf::from(folder), |below| home.join(below))
}

impl UsedFolders {
    #[must_use]
    pub fn in_the_folder(folder: &Path, home: &Path) -> Self {
        let path = folder.join(NAME_OF_THE_FILE);
        let mut last_first = written_in(&path).unwrap_or_else(|cause| {
            eprintln!("hanji-app: the folders used before were not read: {cause}");
            Vec::new()
        });
        last_first.truncate(MOST_FOLDERS);
        Self {
            path,
            home: home.to_owned(),
            last_first,
        }
    }

    #[must_use]
    pub fn last_first(&self) -> &[String] {
        &self.last_first
    }

    pub fn note_a_tab_in(&mut self, folder: &str) -> io::Result<()> {
        let folder = named_from_the_home(folder, &self.home);
        if self.last_first.first() == Some(&folder) {
            return Ok(());
        }
        self.last_first.retain(|held| *held != folder);
        self.last_first.insert(0, folder);
        self.last_first.truncate(MOST_FOLDERS);
        self.write()
    }

    pub fn forget(&mut self, folder: &str) -> io::Result<()> {
        let folder = named_from_the_home(folder, &self.home);
        if !self.last_first.contains(&folder) {
            return Ok(());
        }
        self.last_first.retain(|held| *held != folder);
        self.write()
    }

    fn write(&self) -> io::Result<()> {
        let written = serde_json::to_vec(&self.last_first)?;
        let new = self.path.with_added_extension("new");
        fs::write(&new, written)?;
        fs::rename(&new, &self.path)
    }
}
