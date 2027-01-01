#[cfg(windows)]
use std::path::Path;

pub const THE_HOME: &str = "~/";
const MOST_OFFERED_BESIDE_THE_HOME: usize = 3;

#[must_use]
pub fn folders_to_start_in(last_used_first: &[String]) -> Vec<String> {
    let others = last_used_first.iter().filter(|folder| *folder != THE_HOME);
    others
        .take(MOST_OFFERED_BESIDE_THE_HOME)
        .cloned()
        .chain([THE_HOME.to_owned()])
        .collect()
}

#[cfg(windows)]
pub const FORMS_OF_A_FOLDER: &str =
    "an absolute path, such as `C:/work`, or one that starts with `~`";
#[cfg(not(windows))]
pub const FORMS_OF_A_FOLDER: &str = "an absolute path, or one that starts with `~/`";

#[cfg(any(windows, test))]
fn is_in_the_home_on_windows(text: &str) -> bool {
    text.strip_prefix('~')
        .is_some_and(|below| below.is_empty() || below.starts_with(['\\', '/']))
}

#[cfg(windows)]
#[must_use]
pub fn is_a_folder(text: &str) -> bool {
    Path::new(text).is_absolute() || is_in_the_home_on_windows(text)
}

#[cfg(not(windows))]
#[must_use]
pub fn is_a_folder(text: &str) -> bool {
    text.starts_with('/') || text.starts_with("~/")
}

#[cfg(test)]
mod tests {
    use super::{is_a_folder, is_in_the_home_on_windows};

    #[test]
    fn the_sign_of_the_home_stands_alone_or_before_either_slash_on_windows() {
        for text in ["~", "~\\", "~/", "~\\work", "~/work", "~\\work/play"] {
            assert!(is_in_the_home_on_windows(text), "{text}");
        }
        for text in ["", "work", "~work", "~person\\work", "work\\~", "C:\\~"] {
            assert!(!is_in_the_home_on_windows(text), "{text}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_folder_of_windows_is_on_a_drive_on_a_share_or_in_the_home() {
        for text in [
            "C:\\work",
            "C:/work",
            "C:\\my work",
            "c:\\",
            "\\\\wsl.localhost\\Ubuntu\\home",
            "\\\\localhost\\C$\\work",
            "~",
            "~\\work",
            "~/work",
        ] {
            assert!(is_a_folder(text), "{text}");
        }
        for text in ["", "work", "/work", "\\work", "C:", "C:work", "~work"] {
            assert!(!is_a_folder(text), "{text}");
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn a_folder_of_macos_starts_with_a_slash_or_with_the_sign_of_the_home_and_one() {
        for text in ["/", "/work", "~/", "~/work"] {
            assert!(is_a_folder(text), "{text}");
        }
        for text in [
            "",
            "work",
            "~",
            "~work",
            "~\\work",
            "C:\\work",
            "C:/work",
            "\\\\localhost\\C$\\work",
        ] {
            assert!(!is_a_folder(text), "{text}");
        }
    }
}
