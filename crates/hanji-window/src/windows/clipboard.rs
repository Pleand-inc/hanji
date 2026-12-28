use std::time::Instant;

use hanji_configuration::pipe::told::Answer;
use winsafe::{HCLIPBOARD, HWND, SysResult, co};

use crate::clipboard::{Content, bytes_of};
use crate::errands::{Errand, Errands};
use crate::said::Said;

const TIMER: usize = 2;
const MILLISECONDS_BETWEEN_TWO_TRIES: u32 = 10;

#[derive(Default)]
pub struct ErrandsAtTheClipboard {
    errands: Errands,
    has_a_timer: bool,
}

impl ErrandsAtTheClipboard {
    pub fn add(&mut self, errand: Errand) {
        self.errands.add(errand, Instant::now());
    }

    pub fn run(&mut self, window: &HWND) -> Vec<Said> {
        let mut said = Vec::new();
        while let Some(answer) = self.errands.answer_the_first(Instant::now(), |errand| {
            run_with_the_clipboard(errand, window)
        }) {
            said.push(answer);
        }
        self.keep_a_timer_while_one_waits(window);
        said
    }

    fn keep_a_timer_while_one_waits(&mut self, window: &HWND) {
        let is_to_have_one = !self.errands.are_done();
        if is_to_have_one && !self.has_a_timer {
            let timer = window.SetTimer(TIMER, MILLISECONDS_BETWEEN_TWO_TRIES, None);
            self.has_a_timer = timer.is_ok();
        }
        if !is_to_have_one && self.has_a_timer {
            window.KillTimer(TIMER).unwrap_or_else(drop);
            self.has_a_timer = false;
        }
    }
}

fn run_with_the_clipboard(errand: &Errand, window: &HWND) -> Option<Said> {
    let Ok(clipboard) = window.OpenClipboard() else {
        return None;
    };
    Some(match errand {
        Errand::Write { number, text } => Said::ClipboardWritten(Answer {
            number: *number,
            is_done: write(text, &clipboard).is_ok(),
        }),
        Errand::Read {
            question,
            most_bytes,
        } => Said::Clipboard {
            question: *question,
            holds: content_of(&clipboard).answer(*most_bytes),
        },
    })
}

fn write(text: &str, clipboard: &HCLIPBOARD) -> SysResult<()> {
    clipboard.EmptyClipboard()?;
    clipboard.SetClipboardData(co::CF::UNICODETEXT, &bytes_of(text))
}

fn content_of(clipboard: &HCLIPBOARD) -> Content {
    Content {
        files: clipboard.GetClipboardData(co::CF::HDROP).ok(),
        text: clipboard.GetClipboardData(co::CF::UNICODETEXT).ok(),
    }
}
