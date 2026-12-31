const PART_OF_A_SYLLABLE: f32 = if cfg!(windows) { 1.0 } else { 0.9 };

const fn part_of(letter: char) -> f32 {
    match letter {
        ' ' | '.' | ',' | ':' | ';' | '\'' | '!' | '|' | 'i' | 'j' | 'l' | 'I' => 0.31,
        'f' | 'r' | 't' | '(' | ')' | '[' | ']' | '{' | '}' | '/' | '\\' | '-' | '*' | '"' => 0.48,
        'm' | 'M' | 'W' | '@' | '%' | '&' => 0.97,
        'A'..='Z' | 'w' | '+' | '<' | '=' | '>' | '^' | '~' => 0.77,
        _ if letter.is_ascii() => 0.64,
        _ => PART_OF_A_SYLLABLE,
    }
}

#[must_use]
pub fn width_of(text: &str, points: f32) -> f32 {
    text.chars().map(part_of).sum::<f32>() * points
}

#[must_use]
pub fn lines_within(text: &str, (width, points): (f32, f32)) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || width_of(&longer, points) <= width {
            line = longer;
        } else {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    lines.push(line);
    lines
}
