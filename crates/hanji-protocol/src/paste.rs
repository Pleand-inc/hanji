pub const MOST_BYTES_OF_A_PASTE: usize = 1_000_000;

const MARK_BEFORE: &str = "\u{1B}[200~";
const MARK_AFTER: &str = "\u{1B}[201~";

fn with_line_feeds(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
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
    pub fn without_the_line_ends_at_its_end(mut self) -> Self {
        let kept = self.text.trim_end_matches('\n').len();
        self.text.truncate(kept);
        self
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    #[must_use]
    pub fn is_white_space_alone(&self) -> bool {
        self.text.trim().is_empty()
    }

    #[must_use]
    pub fn count_of_lines(&self) -> usize {
        self.text.lines().count()
    }

    #[must_use]
    pub fn needs_marks(&self) -> bool {
        self.text.contains('\n')
    }

    #[must_use]
    pub fn bytes(&self, is_marked: bool) -> Vec<u8> {
        if is_marked {
            format!("{MARK_BEFORE}{}{MARK_AFTER}", self.text).into_bytes()
        } else {
            self.text.replace('\n', "\r").into_bytes()
        }
    }
}
