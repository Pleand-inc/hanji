use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hanji_protocol::numbers::TabNumber;

const NAME_OF_THE_FILE: &str = "shown-tab";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LastTab {
    path: PathBuf,
    kept: Option<TabNumber>,
}

impl LastTab {
    #[must_use]
    pub fn in_the_folder(folder: &Path) -> Self {
        let path = folder.join(NAME_OF_THE_FILE);
        let kept = fs::read_to_string(&path)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .map(TabNumber);
        Self { path, kept }
    }

    #[must_use]
    pub fn number(&self) -> Option<TabNumber> {
        self.kept
    }

    pub fn keep(&mut self, tab: TabNumber) -> io::Result<()> {
        if self.kept == Some(tab) {
            return Ok(());
        }
        self.kept = Some(tab);
        let new = self.path.with_added_extension("new");
        fs::write(&new, format!("{}\n", tab.0))?;
        fs::rename(&new, &self.path)
    }
}
