use hanji_protocol::paste::Paste;
use hanji_system::distributions::as_this_distribution_names;

#[cfg(windows)]
pub use self::paths_for_windows as paths_for_this_system;
#[cfg(unix)]
pub use self::paths_in_quotes_of_a_posix_shell as paths_for_this_system;

pub const SENTENCE_ABOUT_A_LARGE_PASTE: &str =
    "1MB보다 큰 글은 붙여넣을 수 없어요. 파일로 저장해서 경로를 붙여넣어 주세요";
pub const SENTENCE_ABOUT_A_PASTE_WITHOUT_A_TEXT: &str =
    "클립보드에서 글을 읽지 못해서 붙여넣지 못했어요. 글을 복사하고 다시 붙여넣어 주세요";

#[must_use]
pub fn paths_in_quotes_of_a_posix_shell(files: &[String]) -> String {
    let quoted: Vec<String> = files
        .iter()
        .map(|file| format!("'{}'", file.replace('\'', r"'\''")))
        .collect();
    quoted.join(" ")
}

#[must_use]
pub fn paths_for_the_distribution(distribution: &str, files: &[String]) -> String {
    let named: Vec<String> = files
        .iter()
        .map(|file| as_this_distribution_names(distribution, file).unwrap_or_else(|| file.clone()))
        .collect();
    paths_in_quotes_of_a_posix_shell(&named)
}

fn stands_without_quotes_on_windows(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '\\' | '/' | ':' | '.' | '-' | '_')
}

#[must_use]
pub fn paths_for_windows(files: &[String]) -> String {
    let written: Vec<String> = files
        .iter()
        .map(|file| {
            if file.chars().all(stands_without_quotes_on_windows) {
                file.clone()
            } else {
                format!("\"{file}\"")
            }
        })
        .collect();
    written.join(" ")
}

#[must_use]
pub fn question_about(paste: &Paste) -> String {
    format!(
        "{}줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요",
        paste.count_of_lines()
    )
}
