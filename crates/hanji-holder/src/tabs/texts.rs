use std::ffi::OsStr;
use std::path::Path;

use hanji_protocol::viewer::Prompt;

use super::characters::{breaks_a_line, can_be_seen};
use super::names::{start_that_fits, without_hidden_characters};
use crate::records::{Text, Texts};

const MOST_BYTES_OF_A_FOLDER_THAT_IS_SENT_WHOLE: usize = 4_096;
const HOME_FOLDER_AS_A_PERSON_WRITES_IT: &str = "~";

fn shows_something(text: &str) -> bool {
    text.chars().any(can_be_seen)
}

#[must_use]
pub fn what_is_kept_of(text: &str) -> String {
    let line = text
        .split(breaks_a_line)
        .map(without_hidden_characters)
        .find(|line| shows_something(line))
        .unwrap_or_default();
    Some(start_that_fits(&line))
        .filter(|kept| shows_something(kept))
        .unwrap_or_default()
}

fn last_part_of(folder: &str) -> &str {
    Path::new(folder)
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or_default()
}

#[must_use]
pub fn what_is_sent_of_the_folder(folder: String) -> String {
    if folder.len() <= MOST_BYTES_OF_A_FOLDER_THAT_IS_SENT_WHOLE {
        folder
    } else {
        what_is_kept_of(last_part_of(&folder))
    }
}

fn place_named_by(folder: &str, home: &Path) -> String {
    let folder_of_a_path = Path::new(folder);
    if folder_of_a_path == home || folder_of_a_path == Path::new(HOME_FOLDER_AS_A_PERSON_WRITES_IT)
    {
        String::new()
    } else {
        what_is_kept_of(last_part_of(folder))
    }
}

fn is_a_command(kept: &str) -> bool {
    kept.split(char::is_whitespace)
        .next()
        .and_then(|word| word.strip_prefix('/'))
        .is_some_and(|rest| !rest.contains('/'))
}

impl Text {
    pub(super) fn in_force(&self) -> &str {
        if self.told.is_empty() {
            &self.of_a_prompt
        } else {
            &self.told
        }
    }

    fn is_told(&mut self, told: Option<&str>) {
        if let Some(told) = told {
            self.told = what_is_kept_of(told);
        }
    }
}

impl Texts {
    pub(super) fn of_a_new_tab_in(folder: &str, home: &Path) -> Self {
        Self {
            place: Text {
                of_a_prompt: place_named_by(folder, home),
                ..Text::default()
            },
            ..Self::default()
        }
    }

    pub(super) fn are_told(&mut self, asked: Option<&str>, place: Option<&str>) {
        self.asked.is_told(asked);
        self.place.is_told(place);
    }

    pub(super) fn are_given_by(&mut self, prompt: &Prompt, (session, home): (&str, &Path)) {
        let kept = what_is_kept_of(&prompt.text);
        let is_a_request = !kept.is_empty() && !is_a_command(&kept);
        if is_a_request && self.session_of_the_last_request.as_deref() != Some(session) {
            self.asked.of_a_prompt = kept;
            self.session_of_the_last_request = Some(session.to_owned());
        }
        if let Some(folder) = &prompt.folder {
            self.place.of_a_prompt = place_named_by(folder, home);
        }
    }
}
