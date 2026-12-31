const PART_OF_A_WIDE_LETTER: f32 = 0.95;
const PART_OF_A_NARROW_LETTER: f32 = 0.58;

#[must_use]
pub fn width_of(text: &str, points: f32) -> f32 {
    text.chars()
        .map(|letter| {
            if letter.is_ascii() {
                PART_OF_A_NARROW_LETTER
            } else {
                PART_OF_A_WIDE_LETTER
            }
        })
        .sum::<f32>()
        * points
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
