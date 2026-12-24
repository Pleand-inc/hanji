use std::str;

use super::Terminal;
use crate::base64::text_in;
use crate::directory::directory_in;
use crate::refusal::Refusal;
use crate::replies::{ColorOf, EndOfAnOsc, Reply};
use crate::splitting::split_once;
use crate::state::demand;
use crate::status_reading::request_in;
use crate::title::title_in;

pub const MOST_BYTES_OF_A_COPIED_TEXT: usize = 1_000_000;
const QUERY: &[u8] = b"?";

impl Terminal {
    pub(super) fn obey_an_osc(&mut self, string: &[u8], end: EndOfAnOsc) {
        let Some((command, text)) = split_once(string, b';') else {
            return;
        };
        match command {
            b"0" | b"2" => self.set_the_title(text),
            b"7" => self.set_the_directory(text),
            b"8" => self.obey_a_link(text),
            b"10" if text == QUERY => self.answer_with_a_color(ColorOf::Text, end),
            b"11" if text == QUERY => self.answer_with_a_color(ColorOf::Background, end),
            b"52" => self.copy_a_text(text),
            b"133" => self.obey_a_mark_of_the_shell(text),
            b"7501" if text == QUERY => self.answer(Reply::StatusesThatCount(end)),
            b"7501" => self.take_a_status_report(text),
            _ => {}
        }
    }

    pub(super) fn obey_a_dcs(&mut self, string: &[u8]) {
        if let Some(setting) = string.strip_prefix(b"$q") {
            self.answer_with_a_setting(setting);
        }
    }

    fn set_the_title(&mut self, text: &[u8]) {
        if let Some(title) = self.with_room(|_| title_in(text)) {
            self.title = title;
        }
    }

    fn set_the_directory(&mut self, address: &[u8]) {
        if let Some(directory) = self.with_room(|_| directory_in(address)) {
            self.directory = Some(directory);
        }
    }

    fn copy_a_text(&mut self, text: &[u8]) {
        let Some((b"c" | b"", data)) = split_once(text, b';') else {
            return;
        };
        if let Some(text) = self.with_room(|_| copied_text_in(data)) {
            self.copied_text = Some(text);
        }
    }

    fn take_a_status_report(&mut self, text: &[u8]) {
        let Some(request) = self.with_room(|_| request_in(text)) else {
            return;
        };
        let has_room = self
            .with_room(|terminal| Ok(terminal.statuses.make_room_for(&request)?))
            .is_some();
        if has_room {
            self.statuses.obey(request);
        }
    }
}

fn copied_text_in(data: &[u8]) -> Result<String, Refusal> {
    let Ok(data) = str::from_utf8(data) else {
        return Err(Refusal::NotTaken);
    };
    let mut signs = String::new();
    signs.try_reserve_exact(data.len())?;
    signs.extend(data.chars().filter(|sign| !sign.is_control()));
    demand(!signs.is_empty())?;
    let text = text_in(signs.as_bytes())?;
    demand(text.len() <= MOST_BYTES_OF_A_COPIED_TEXT)?;
    Ok(text)
}
