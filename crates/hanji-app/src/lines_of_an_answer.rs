use hanji_engine::unicode::cells_of;
use unicode_segmentation::UnicodeSegmentation;

const COLUMNS_OF_A_LINE: usize = 56;
const MOST_BYTES_OF_AN_ANSWER: usize = 4_096;
const WHAT_FOLLOWS_A_CUT: char = '…';

#[derive(Debug, Default)]
struct Lines {
    ended: Vec<String>,
    last: String,
    columns: usize,
}

fn columns_of(text: &str) -> usize {
    text.graphemes(true)
        .map(|cluster| {
            let letters: Vec<char> = cluster.chars().collect();
            usize::from(cells_of(&letters))
        })
        .sum()
}

impl Lines {
    fn end_the_line(&mut self) {
        self.ended.push(std::mem::take(&mut self.last));
        self.columns = 0;
    }

    fn put(&mut self, text: &str, columns: usize) {
        self.last.push_str(text);
        self.columns += columns;
    }

    fn put_letter_by_letter(&mut self, word: &str) {
        for letter in word.graphemes(true) {
            let columns = columns_of(letter);
            if self.columns + columns > COLUMNS_OF_A_LINE {
                self.end_the_line();
            }
            self.put(letter, columns);
        }
    }

    fn add(&mut self, word: &str) {
        let columns = columns_of(word);
        let is_the_first = self.columns == 0;
        let is_room_left = self.columns + 1 + columns <= COLUMNS_OF_A_LINE;
        if !is_the_first && is_room_left {
            self.put(" ", 1);
            self.put(word, columns);
            return;
        }
        if !is_the_first {
            self.end_the_line();
        }
        self.put_letter_by_letter(word);
    }

    fn of(text: &str) -> Vec<String> {
        let mut lines = Self::default();
        for word in text.split(' ') {
            lines.add(word);
        }
        lines.end_the_line();
        lines.ended
    }
}

fn cut_after(text: &str, bytes: usize) -> String {
    let end = text
        .grapheme_indices(true)
        .map(|(start, letter)| start + letter.len())
        .take_while(|end| *end <= bytes)
        .last()
        .unwrap_or_default();
    let kept = text.get(..end).unwrap_or_default();
    format!("{kept}{WHAT_FOLLOWS_A_CUT}")
}

#[must_use]
pub fn broken_and_cut(texts: &[String]) -> Vec<String> {
    let mut left = MOST_BYTES_OF_AN_ANSWER + WHAT_FOLLOWS_A_CUT.len_utf8();
    let mut lines = Vec::new();
    for text in texts {
        if text.len() > left {
            lines.extend(Lines::of(&cut_after(text, left)));
            break;
        }
        left -= text.len();
        lines.extend(Lines::of(text));
    }
    lines
}

#[must_use]
pub fn cut_after_letters(text: &str, most: usize) -> String {
    let mut letters = text.graphemes(true);
    let kept: String = letters.by_ref().take(most).collect();
    if letters.next().is_some() {
        format!("{kept}{WHAT_FOLLOWS_A_CUT}")
    } else {
        kept
    }
}
