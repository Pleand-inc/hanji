use hanji_protocol::paste::Paste;

pub const SENTENCE_ABOUT_A_LARGE_PASTE: &str =
    "1MB보다 큰 글은 붙여넣을 수 없어요. 파일로 저장해서 경로를 붙여넣어 주세요";

#[must_use]
pub fn paths_in_quotes(files: &[String]) -> String {
    let quoted: Vec<String> = files
        .iter()
        .map(|file| format!("'{}'", file.replace('\'', r"'\''")))
        .collect();
    quoted.join(" ")
}

#[must_use]
pub fn question_about(paste: &Paste) -> String {
    format!(
        "{}줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요",
        paste.count_of_lines()
    )
}
