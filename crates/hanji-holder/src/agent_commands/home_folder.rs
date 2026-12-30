use std::path::{Path, PathBuf};

#[cfg(windows)]
use hanji_system::distributions::as_a_distribution_names;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HomeFolder {
    of_the_user: PathBuf,
    other_names: Vec<PathBuf>,
}

#[cfg(windows)]
fn other_names_of(of_the_user: &Path, of_the_shell: Option<PathBuf>) -> Vec<PathBuf> {
    of_the_shell
        .into_iter()
        .chain(
            of_the_user
                .to_str()
                .and_then(as_a_distribution_names)
                .map(PathBuf::from),
        )
        .collect()
}

#[cfg(unix)]
fn other_names_of(_of_the_user: &Path, of_the_shell: Option<PathBuf>) -> Vec<PathBuf> {
    of_the_shell.into_iter().collect()
}

impl HomeFolder {
    #[must_use]
    pub fn of_the_user_and_the_shell(of_the_user: PathBuf, of_the_shell: Option<PathBuf>) -> Self {
        Self {
            other_names: other_names_of(&of_the_user, of_the_shell),
            of_the_user,
        }
    }

    pub(super) fn in_place_of(&self, folder: &str) -> Option<&str> {
        let folder = Path::new(folder);
        if self.other_names.iter().any(|name| name == folder) {
            self.of_the_user.to_str()
        } else {
            None
        }
    }
}
