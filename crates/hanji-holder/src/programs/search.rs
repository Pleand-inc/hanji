use std::path::PathBuf;

use hanji_system::files::may_be_run;

use super::named::{OF_THE_HOME, absolute, inside};

fn in_a_folder_of(folders: &[PathBuf], name: &str) -> Option<PathBuf> {
    folders
        .iter()
        .map(|folder| folder.join(name))
        .find(|path| may_be_run(path))
}

pub struct Places {
    pub home: PathBuf,
    pub folders: Vec<PathBuf>,
}

impl Places {
    pub fn program_named(&self, name: &str) -> Option<PathBuf> {
        if let Some(rest) = name.strip_prefix(OF_THE_HOME) {
            return Some(inside(&self.home, rest)).filter(|path| may_be_run(path));
        }
        if name.contains('/') {
            return absolute(name).filter(|path| may_be_run(path));
        }
        in_a_folder_of(&self.folders, name)
    }
}
