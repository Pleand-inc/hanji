use crate::keys::CSI;

pub const MOST_BYTES_OF_A_PASTE: usize = 1_000_000;
pub const SENTENCE_ABOUT_A_LARGE_PASTE: &str =
    "1MB보다 큰 글은 붙여넣을 수 없어요. 파일로 저장해서 경로를 붙여넣어 주세요";

fn with_line_feeds(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

#[must_use]
pub fn paths_in_quotes(files: &[String]) -> String {
    let quoted: Vec<String> = files
        .iter()
        .map(|file| format!("'{}'", file.replace('\'', r"'\''")))
        .collect();
    quoted.join(" ")
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Paste {
    text: String,
}

impl Paste {
    #[must_use]
    pub fn of(text: &str) -> Self {
        let text = with_line_feeds(text);
        Self {
            text: text
                .chars()
                .filter(|letter| !letter.is_control() || matches!(letter, '\t' | '\n'))
                .collect(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    #[must_use]
    pub fn count_of_lines(&self) -> usize {
        self.text.lines().count()
    }

    #[must_use]
    pub fn asks_first(&self, is_marked: bool) -> bool {
        !is_marked && self.text.contains('\n')
    }

    #[must_use]
    pub fn question(&self) -> String {
        format!(
            "{}줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요",
            self.count_of_lines()
        )
    }

    #[must_use]
    pub fn bytes(&self, is_marked: bool) -> Vec<u8> {
        if is_marked {
            format!("{CSI}200~{}{CSI}201~", self.text).into_bytes()
        } else {
            self.text.replace('\n', "\r").into_bytes()
        }
    }
}
