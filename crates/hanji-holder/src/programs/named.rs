use std::path::{Component, Path, PathBuf};

use rustix::fs::{Access, access};

const OF_THE_HOME: &str = "~/";

fn inside(home: &Path, rest: &str) -> PathBuf {
    let parts = Path::new(rest)
        .components()
        .filter(|part| *part != Component::RootDir);
    home.components().chain(parts).collect()
}

fn depth_after(depth: usize, part: Component<'_>) -> Option<usize> {
    match part {
        Component::Normal(_) => depth.checked_add(1),
        Component::ParentDir => depth.checked_sub(1),
        Component::Prefix(_) | Component::RootDir | Component::CurDir => Some(depth),
    }
}

fn never_leaves(rest: &str) -> bool {
    Path::new(rest)
        .components()
        .try_fold(0, depth_after)
        .is_some()
}

fn absolute(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    path.is_absolute().then(|| path.components().collect())
}

pub fn folder_named(name: &str, home: &Path) -> Option<PathBuf> {
    name.strip_prefix(OF_THE_HOME).map_or_else(
        || absolute(name),
        |rest| never_leaves(rest).then(|| inside(home, rest)),
    )
}

pub fn may_be_run(path: &Path) -> bool {
    path.is_file() && access(path, Access::EXEC_OK).is_ok()
}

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

#[cfg(test)]
mod tests {
    use super::folder_named;
    use std::path::{Path, PathBuf};

    fn folder_of_ada(name: &str) -> Option<PathBuf> {
        folder_named(name, Path::new("/Users/ada"))
    }

    #[test]
    fn a_folder_is_an_absolute_path() {
        assert_eq!(folder_of_ada("/usr/share/"), Some("/usr/share".into()));
    }

    #[test]
    fn a_folder_that_begins_with_the_sign_of_the_home_lies_in_it() {
        assert_eq!(folder_of_ada("~/work"), Some("/Users/ada/work".into()));
        assert_eq!(folder_of_ada("~/"), Some("/Users/ada".into()));
        assert_eq!(folder_of_ada("~//etc"), Some("/Users/ada/etc".into()));
        assert_eq!(
            folder_of_ada("~/work/../play"),
            Some("/Users/ada/work/../play".into())
        );
    }

    #[test]
    fn a_path_that_leaves_the_home_is_no_folder() {
        assert_eq!(folder_of_ada("~/../other"), None);
        assert_eq!(folder_of_ada("~/work/../../other"), None);
    }

    #[test]
    fn another_kind_of_path_is_no_folder() {
        for name in ["work/home", "~", "~other/work", ""] {
            assert_eq!(folder_of_ada(name), None, "{name}");
        }
    }
}
