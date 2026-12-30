const GROUPS_OF_AN_IDENTIFIER: [usize; 5] = [8, 4, 4, 4, 12];

fn is_an_identifier(word: &str) -> bool {
    let digits = word
        .strip_prefix('{')
        .and_then(|word| word.strip_suffix('}'))
        .unwrap_or(word);
    digits.split('-').map(str::len).eq(GROUPS_OF_AN_IDENTIFIER)
        && digits
            .chars()
            .all(|letter| letter == '-' || letter.is_ascii_hexdigit())
}

pub fn distribution_chosen_by(
    words: &[&str],
    default_one: impl FnOnce() -> Option<String>,
) -> Option<String> {
    if words.first().is_some_and(|word| is_an_identifier(word)) {
        return None;
    }
    let mut named = None;
    let mut words = words.iter().copied();
    while let Some(word) = words.next() {
        match word {
            "--" | "-e" | "--exec" => break,
            "--distribution-id" | "--system" => return None,
            "-d" | "--distribution" => named = words.next(),
            "-u" | "--user" | "--cd" | "--shell-type" | "--parent-console" => {
                words.next();
            }
            other if other == "~" || other.starts_with('-') => {}
            _ => break,
        }
    }
    named.map(str::to_owned).or_else(default_one)
}
