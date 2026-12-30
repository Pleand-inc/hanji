const DRIVES_IN_A_DISTRIBUTION: &str = "/mnt";
const TOP_OF_A_DISTRIBUTION: &str = "/";
const START_OF_THE_LONG_FORM: &str = r"\\?\";
const START_OF_A_SHARE: &str = r"\\";
const COMPUTERS_THAT_SHARE_THE_DISTRIBUTIONS: [&str; 2] = ["wsl.localhost", "wsl$"];
const SEPARATORS: [char; 2] = ['\\', '/'];

fn parts_of(rest: &str) -> String {
    rest.split(SEPARATORS)
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}

fn letter_and_rest(path: &str) -> Option<(char, &str)> {
    let path = path.strip_prefix(START_OF_THE_LONG_FORM).unwrap_or(path);
    let (drive, rest) = path.split_once(':')?;
    let mut letters = drive.chars();
    let letter = letters.next().filter(char::is_ascii_alphabetic)?;
    (letters.next().is_none() && rest.starts_with(SEPARATORS)).then_some((letter, rest))
}

#[must_use]
pub fn as_a_distribution_names(path: &str) -> Option<String> {
    let (letter, rest) = letter_and_rest(path)?;
    let drive = format!("{DRIVES_IN_A_DISTRIBUTION}/{}", letter.to_ascii_lowercase());
    let parts = parts_of(rest);
    Some(if parts.is_empty() {
        drive
    } else {
        format!("{drive}/{parts}")
    })
}

fn inside_the_share_of(distribution: &str, path: &str) -> Option<String> {
    let (computer, rest) = path.strip_prefix(START_OF_A_SHARE)?.split_once('\\')?;
    let (name, rest) = rest.split_once('\\').unwrap_or((rest, ""));
    let is_shared = COMPUTERS_THAT_SHARE_THE_DISTRIBUTIONS
        .iter()
        .any(|other| computer.eq_ignore_ascii_case(other));
    (is_shared && name.to_lowercase() == distribution.to_lowercase())
        .then(|| format!("{TOP_OF_A_DISTRIBUTION}{}", parts_of(rest)))
}

#[must_use]
pub fn as_this_distribution_names(distribution: &str, path: &str) -> Option<String> {
    as_a_distribution_names(path).or_else(|| inside_the_share_of(distribution, path))
}
