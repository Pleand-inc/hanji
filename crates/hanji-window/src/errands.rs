use std::collections::VecDeque;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::told::{Answer, Clipboard};

use crate::said::Said;

pub const LONGEST_TIME_TO_TRY: Duration = Duration::from_millis(200);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Errand {
    Write { number: u32, text: String },
    Read { question: u32, most_bytes: u32 },
}

#[derive(Default, Debug)]
pub struct Errands {
    waiting: VecDeque<(Instant, Errand)>,
}

impl Errand {
    fn answer_without_the_clipboard(&self) -> Said {
        match self {
            Self::Write { number, .. } => Said::ClipboardWritten(Answer {
                number: *number,
                is_done: false,
            }),
            Self::Read { question, .. } => Said::Clipboard {
                question: *question,
                holds: Clipboard::NeitherTextNorFiles,
            },
        }
    }
}

impl Errands {
    pub fn add(&mut self, errand: Errand, now: Instant) {
        self.waiting.push_back((now, errand));
    }

    #[must_use]
    pub fn are_done(&self) -> bool {
        self.waiting.is_empty()
    }

    pub fn answer_the_first(
        &mut self,
        now: Instant,
        run: impl FnOnce(&Errand) -> Option<Said>,
    ) -> Option<Said> {
        let (came, errand) = self.waiting.front()?;
        let is_given_up = now.duration_since(*came) >= LONGEST_TIME_TO_TRY;
        let answer =
            run(errand).or_else(|| is_given_up.then(|| errand.answer_without_the_clipboard()))?;
        self.waiting.pop_front();
        Some(answer)
    }
}
