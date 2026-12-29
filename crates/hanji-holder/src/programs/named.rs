use std::path::{Component, Path, PathBuf};

#[cfg(any(windows, test))]
const SLASHES_OF_WINDOWS: [char; 2] = ['\\', '/'];

#[cfg(any(windows, test))]
fn below_the_home_on_windows(name: &str) -> Option<&str> {
    let below = name.strip_prefix('~')?;
    let is_in_it = below.is_empty() || below.starts_with(SLASHES_OF_WINDOWS);
    is_in_it.then(|| below.trim_start_matches(SLASHES_OF_WINDOWS))
}

#[cfg(windows)]
pub fn below_the_home(name: &str) -> Option<&str> {
    below_the_home_on_windows(name)
}

#[cfg(not(windows))]
pub fn below_the_home(name: &str) -> Option<&str> {
    name.strip_prefix("~/")
}

pub fn inside(home: &Path, rest: &str) -> PathBuf {
    let parts = Path::new(rest)
        .components()
        .filter(|part| *part != Component::RootDir);
    home.components().chain(parts).collect()
}

fn depth_after(depth: usize, part: Component<'_>) -> Option<usize> {
    match part {
        Component::Normal(_) => depth.checked_add(1),
        Component::ParentDir => depth.checked_sub(1),
        Component::Prefix(_) => None,
        Component::RootDir | Component::CurDir => Some(depth),
    }
}

fn never_leaves(rest: &str) -> bool {
    Path::new(rest)
        .components()
        .try_fold(0, depth_after)
        .is_some()
}

pub fn absolute(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    path.is_absolute().then(|| path.components().collect())
}

pub fn folder_named(name: &str, home: &Path) -> Option<PathBuf> {
    below_the_home(name).map_or_else(
        || absolute(name),
        |rest| never_leaves(rest).then(|| inside(home, rest)),
    )
}

#[cfg(test)]
mod tests_of_the_sign_of_the_home {
    use super::below_the_home_on_windows;

    #[test]
    fn the_sign_of_the_home_stands_alone_or_before_either_slash_on_windows() {
        for (name, below) in [
            ("~", Some("")),
            ("~\\", Some("")),
            ("~\\work", Some("work")),
            ("~/work\\play", Some("work\\play")),
            ("~\\\\server\\share", Some("server\\share")),
            ("~work", None),
            ("work\\~", None),
            ("C:\\work", None),
            ("", None),
        ] {
            assert_eq!(below_the_home_on_windows(name), below, "{name}");
        }
    }
}

#[cfg(all(test, windows))]
mod tests_on_windows {
    use super::folder_named;
    use std::path::Path;

    fn folder_of_a_person(name: &str) -> Option<String> {
        let folder = folder_named(name, Path::new("C:\\Users\\person"))?;
        folder.to_str().map(str::to_owned)
    }

    #[test]
    fn a_folder_is_a_path_on_a_drive_on_a_share_or_in_the_home() {
        for (name, folder) in [
            ("C:\\work", "C:\\work"),
            ("C:/my work/", "C:\\my work"),
            ("\\\\localhost\\C$\\work", "\\\\localhost\\C$\\work"),
            ("~", "C:\\Users\\person"),
            ("~/", "C:\\Users\\person"),
            ("~\\work", "C:\\Users\\person\\work"),
            ("~/work", "C:\\Users\\person\\work"),
            ("~\\work\\..\\play", "C:\\Users\\person\\work\\..\\play"),
        ] {
            assert_eq!(folder_of_a_person(name).as_deref(), Some(folder), "{name}");
        }
    }

    #[test]
    fn another_text_and_a_path_that_leaves_the_home_are_no_folder() {
        for name in [
            "",
            "work",
            "/work",
            "C:work",
            "~work",
            "~\\..\\other",
            "~/C:\\work",
        ] {
            assert_eq!(folder_of_a_person(name), None, "{name}");
        }
    }
}

#[cfg(all(test, unix))]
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
