use std::collections::VecDeque;

use hanji_configuration::pipe::told::{Key, KeyPhase, Told};

use crate::keys::table::{CODE_OF_ENTER, CODE_OF_THE_ENTER_OF_THE_KEYPAD};
use crate::menus::MenuItem;
use crate::pasting::SENTENCE_ABOUT_A_PASTE_WITHOUT_A_TEXT;
use crate::session::Session;
use crate::session::typing::Taker;
use crate::text_field::first_line_of;

#[derive(Clone, PartialEq, Debug)]
pub(super) struct PasteIntoAField {
    pub(super) question: u32,
    pub(super) taker: Taker,
    given_after_it: VecDeque<Told>,
    has_ended_a_composition: bool,
}

impl PasteIntoAField {
    pub(super) const fn asked_by(question: u32, taker: Taker) -> Self {
        Self {
            question,
            taker,
            given_after_it: VecDeque::new(),
            has_ended_a_composition: false,
        }
    }

    pub(super) fn forget_what_was_composed(&mut self) {
        self.given_after_it.retain(|told| key_in(told).is_some());
    }

    pub(super) fn ends_what_is_composed(&mut self) -> bool {
        let ends = self.is_composed_behind() && !self.has_ended_a_composition;
        self.has_ended_a_composition |= ends;
        ends
    }

    pub(super) fn is_composed_behind(&self) -> bool {
        let last = self.given_after_it.iter().rev().find_map(|told| {
            if let Told::Composition(text) = told {
                Some(!text.is_empty())
            } else if let Told::Text(_) = told {
                Some(false)
            } else {
                None
            }
        });
        last.unwrap_or_default()
    }
}

const fn key_in(told: &Told) -> Option<&Key> {
    if let Told::Key(key) = told {
        Some(key)
    } else {
        None
    }
}

fn is_pressed(key: &Key) -> bool {
    key.phase == KeyPhase::Press
}

fn is_enter(key: &Key) -> bool {
    [CODE_OF_ENTER, CODE_OF_THE_ENTER_OF_THE_KEYPAD].contains(&key.code)
}

fn holds_the_press_of(code: u16, waiting: &VecDeque<Told>) -> bool {
    let mut keys = waiting.iter().rev().filter_map(key_in);
    let last = keys.find(|key| key.code == code);
    last.is_some_and(|key| key.phase != KeyPhase::Release)
}

impl Session {
    pub(super) fn waits_for_its_turn(&mut self, told: &Told) -> bool {
        let waiting = if let Some(code) = key_in(told)
            .filter(|key| key.phase == KeyPhase::Release)
            .map(|key| key.code)
        {
            self.what_holds_the_press_of(code)
        } else if self.goes_on_with_what_is_composed_behind_a_paste(told) {
            self.what_is_composed_behind_a_paste()
        } else if !self.is_typed(told) || self.has_a_question() {
            None
        } else if self.typing.what_waited.is_empty() {
            self.what_waits_for_the_paste_into_the_field_in_front()
        } else {
            Some(&mut self.typing.what_waited)
        };
        if let Some(waiting) = waiting {
            waiting.push_back(told.clone());
            true
        } else {
            false
        }
    }

    fn what_holds_the_press_of(&mut self, code: u16) -> Option<&mut VecDeque<Told>> {
        let typing = &mut self.typing;
        let behind_pastes = typing.pastes_into_fields.iter_mut();
        behind_pastes
            .map(|paste| &mut paste.given_after_it)
            .chain([&mut typing.what_waited])
            .find(|waiting| holds_the_press_of(code, waiting))
    }

    fn goes_on_with_what_is_composed_behind_a_paste(&self, told: &Told) -> bool {
        let is_of_a_composition = matches!(told, Told::Text(_) | Told::Composition(_));
        is_of_a_composition && self.is_typed(told) && self.typing.has_a_composition_behind_a_paste()
    }

    fn what_is_composed_behind_a_paste(&mut self) -> Option<&mut VecDeque<Told>> {
        let mut pastes = self.typing.pastes_into_fields.iter_mut();
        pastes
            .find(|paste| paste.is_composed_behind())
            .map(|paste| &mut paste.given_after_it)
    }

    fn what_waits_for_the_paste_into_the_field_in_front(&mut self) -> Option<&mut VecDeque<Told>> {
        let taker = self.taker_in_front();
        let question = self.field_of(taker)?.question()?;
        let mut pastes = self.typing.pastes_into_fields.iter_mut();
        pastes
            .find(|paste| paste.question == question)
            .map(|paste| &mut paste.given_after_it)
    }

    fn is_typed(&self, told: &Told) -> bool {
        if let Told::Chosen(number) = told {
            MenuItem::numbered(*number).is_some_and(MenuItem::acts_on_a_field)
        } else if matches!(told, Told::Text(_) | Told::Composition(_)) {
            !self.typing.waits_for_an_ended_composition()
        } else {
            matches!(told, Told::Key(_))
        }
    }

    pub(super) fn paste_into_its_field(&mut self, paste: PasteIntoAField, text: Option<String>) {
        let field = self.field_of(paste.taker);
        let Some(field) = field.filter(|field| field.question() == Some(paste.question)) else {
            return;
        };
        let mut waited = paste.given_after_it;
        let begins_with_a_line_end = text
            .as_ref()
            .is_some_and(|text| first_line_of(text).is_empty());
        if text.is_none() || begins_with_a_line_end {
            waited.retain(|told| !key_in(told).is_some_and(|key| is_pressed(key) && is_enter(key)));
        }
        if let Some(text) = text {
            field.paste(&text);
        }
        if begins_with_a_line_end {
            self.tell_why_nothing_was_pasted(SENTENCE_ABOUT_A_PASTE_WITHOUT_A_TEXT);
        }
        waited.append(&mut self.typing.what_waited);
        self.typing.what_waited = waited;
        self.take_what_waited();
    }

    pub(super) fn take_what_waited(&mut self) {
        while let Some(told) = self.typing.what_waited.pop_front() {
            self.take_after_its_wait(told);
            if self.configuration.runtime.has_work() {
                return;
            }
        }
    }

    fn take_after_its_wait(&mut self, told: Told) {
        if self.is_typed(&told)
            && let Some(waiting) = self.what_waits_for_the_paste_into_the_field_in_front()
        {
            waiting.push_back(told);
            return;
        }
        if key_in(&told).is_some_and(is_pressed) && self.has_a_question() {
            return;
        }
        self.typing.is_catching_up = true;
        self.take_at_once(told);
        self.typing.is_catching_up = false;
        if !self.app.takes_input() {
            self.release_every_key();
        }
    }
}
