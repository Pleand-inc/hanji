use hanji_protocol::tabs::Command;

const MOST_LETTERS: usize = 128;
const PLACE_OF_THE_SESSION: &str = "{session}";

pub fn is_a_session(text: &str) -> bool {
    (1..=MOST_LETTERS).contains(&text.len())
        && !text.starts_with('-')
        && text
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

pub fn command_that_continues(session: &str, resume: &Command) -> Command {
    Command {
        program: resume.program.clone(),
        arguments: resume
            .arguments
            .iter()
            .map(|argument| argument.replace(PLACE_OF_THE_SESSION, session))
            .collect(),
    }
}
