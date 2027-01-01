use std::time::{Duration, Instant};

use hanji_configuration::command_palette::{AnswerInThePalette, is_an_expression};
use hanji_configuration::expression::{EndedExpression, Expression, ExpressionNumber};
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::order::Order;

use crate::lines_of_an_answer::{broken_and_cut, cut_after_letters};
use crate::session::Session;

const LONGEST_STAND_OF_THE_ANSWER_BEFORE: Duration = Duration::from_millis(200);
const MOST_LETTERS_TO_SAY: usize = 200;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Awaited {
    number: ExpressionNumber,
    since: Instant,
}

impl Awaited {
    fn answer_before_ends_at(self) -> Instant {
        self.since + LONGEST_STAND_OF_THE_ANSWER_BEFORE
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct AnswerToTheField {
    awaited: Option<Awaited>,
    shown: Option<AnswerInThePalette>,
}

impl AnswerToTheField {
    pub(super) fn shown_at(&self, now: Instant) -> Option<AnswerInThePalette> {
        let is_too_old = self
            .awaited
            .is_some_and(|awaited| now >= awaited.answer_before_ends_at());
        self.shown.clone().filter(|_| !is_too_old)
    }

    pub(super) fn after_a_change_to(&self, text: &str) -> Self {
        let is_an_error = |answer: &&AnswerInThePalette| answer.sentence.is_some();
        let shown = self.shown.as_ref().filter(is_an_error);
        let is_being_corrected = self.awaited.is_none() && is_an_expression(text);
        Self {
            awaited: None,
            shown: shown.filter(|_| is_being_corrected).cloned(),
        }
    }

    fn next_change(&self, now: Instant) -> Option<Instant> {
        self.shown.as_ref()?;
        let end = self.awaited?.answer_before_ends_at();
        Some(end).filter(|end| now < *end)
    }
}

fn what_is_said_of(answer: &AnswerInThePalette) -> String {
    let all: Vec<&str> = answer
        .sentence
        .iter()
        .chain(&answer.lines)
        .map(String::as_str)
        .collect();
    cut_after_letters(&all.join(" "), MOST_LETTERS_TO_SAY)
}

impl Session {
    pub(super) fn run_the_expression(&mut self) -> bool {
        self.follow_the_text_of_the_palette();
        let Some(palette) = &self.command_palette else {
            return false;
        };
        let text = palette.field.text_with_the_composition();
        if !is_an_expression(&text) {
            return false;
        }
        if palette.answer.awaited.is_some() {
            return true;
        }
        self.last_expression += 1;
        let number = ExpressionNumber(self.last_expression);
        let expression = Expression { number, text };
        let is_taken = self.configuration.runtime.run_an_expression(expression);
        if let Some(palette) = self.command_palette.as_mut().filter(|_| is_taken) {
            palette.answer.awaited = Some(Awaited {
                number,
                since: self.now,
            });
        }
        true
    }

    pub(super) fn take_the_end_of_an_expression(&mut self, ended: EndedExpression) {
        let EndedExpression {
            number,
            answer,
            notice_elsewhere,
        } = ended;
        let palette = self.command_palette.as_mut().filter(|palette| {
            let awaited = palette.answer.awaited;
            awaited.is_some_and(|awaited| awaited.number == number)
        });
        let Some(palette) = palette else {
            if let Some(notice) = notice_elsewhere {
                self.tell_of(notice);
            }
            return;
        };
        self.orders.push(Order::Announce(what_is_said_of(&answer)));
        palette.answer = AnswerToTheField {
            awaited: None,
            shown: Some(AnswerInThePalette {
                lines: broken_and_cut(&answer.lines),
                ..answer
            }),
        };
        self.laid_out.go_to_the_start_of(PartName::CommandPalette);
    }

    pub(super) fn await_no_answer(&mut self) {
        if let Some(palette) = &mut self.command_palette {
            palette.answer = AnswerToTheField::default();
        }
    }

    pub(super) fn end_of_the_answer_before(&self, now: Instant) -> Option<Instant> {
        self.command_palette.as_ref()?.answer.next_change(now)
    }
}
