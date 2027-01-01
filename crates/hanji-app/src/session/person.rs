use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use hanji_configuration::moments::{Moment, PersonAtTheWindow};
use hanji_configuration::pipe::told::{Key, KeyPhase, Modifier, MousePhase, Told};
use hanji_configuration::view::ViewedTab;
use hanji_protocol::numbers::TerminalNumber;

use crate::announcing::what_it_asks_for;
use crate::keys::begins_a_line;
use crate::keys::table::{CODE_OF_ENTER, CODE_OF_THE_ENTER_OF_THE_KEYPAD};
use crate::session::Session;

const PAUSE_OF_A_PERSON: Duration = Duration::from_secs(2);
const LONGEST_STAND_OF_A_LINE: Duration = Duration::from_secs(60);

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct Person {
    last_act: Option<Instant>,
    begun_lines: BTreeMap<TerminalNumber, Instant>,
    agents_that_wait: BTreeSet<TerminalNumber>,
}

pub(super) fn waits_for_an_answer(held: &ViewedTab) -> bool {
    what_it_asks_for(held).is_some_and(|asks_for| asks_for.moment == Moment::TabBlocked)
}

fn is_an_act(told: &Told) -> bool {
    match told {
        Told::Key(key) => key.phase != KeyPhase::Release,
        Told::ModifierKey(_)
        | Told::Text(_)
        | Told::Composition(_)
        | Told::Wheel(_)
        | Told::Chosen(_)
        | Told::Pressed(_) => true,
        Told::Mouse(mouse) => mouse.phase != MousePhase::Motion,
        Told::Window(_)
        | Told::ThePointerLeft
        | Told::Clipboard { .. }
        | Told::Drawn(_)
        | Told::Metrics(_)
        | Told::StartedAgain { .. }
        | Told::Opened(_)
        | Told::ClipboardWritten(_)
        | Told::TheWindowWasClosed
        | Told::TheMenuEnded { .. }
        | Told::TheFolderPanelEnded { .. }
        | Told::AskedForTheMenuOf(_)
        | Told::WhatMacosAllows(_)
        | Told::TheNotificationWasClicked(_)
        | Told::TheNotificationWasGiven(_)
        | Told::TheFontsOfOneWidth(_)
        | Told::OfTheOtherWindow(_)
        | Told::TheKeysNotTaken(_) => false,
    }
}

impl Person {
    pub(super) fn note(&mut self, told: &Told, now: Instant) {
        if is_an_act(told) {
            self.last_act = Some(now);
        }
    }

    pub(super) fn begins_a_line_in(&mut self, terminal: TerminalNumber, now: Instant) {
        self.begun_lines
            .retain(|_, given| now < *given + LONGEST_STAND_OF_A_LINE);
        self.begun_lines.insert(terminal, now);
    }

    fn sent_the_line_in(&mut self, terminal: TerminalNumber) {
        self.begun_lines.remove(&terminal);
    }

    pub(super) fn note_which_agents_wait(&mut self, tabs: &[ViewedTab]) {
        let waiting = tabs.iter().filter(|held| waits_for_an_answer(held));
        let agents: BTreeSet<_> = waiting.map(|held| held.tab.agent).collect();
        for answered in self.agents_that_wait.difference(&agents) {
            self.begun_lines.remove(answered);
        }
        self.agents_that_wait = agents;
    }

    fn end_of_the_pause(&self) -> Option<Instant> {
        self.last_act.map(|act| act + PAUSE_OF_A_PERSON)
    }

    fn end_of_the_line_in(&self, terminal: Option<TerminalNumber>) -> Option<Instant> {
        let given = self.begun_lines.get(&terminal?)?;
        Some(*given + LONGEST_STAND_OF_A_LINE)
    }

    fn terminals_with_a_line(&self, now: Instant) -> Vec<TerminalNumber> {
        self.begun_lines
            .iter()
            .filter(|(_, given)| now < **given + LONGEST_STAND_OF_A_LINE)
            .map(|(terminal, _)| *terminal)
            .collect()
    }
}

fn sends_the_line(key: &Key) -> bool {
    [CODE_OF_ENTER, CODE_OF_THE_ENTER_OF_THE_KEYPAD].contains(&key.code)
        && !key.modifiers.hold(Modifier::Shift)
        && !key.modifiers.hold(Modifier::Option)
}

impl Session {
    pub(super) fn note_a_key_for(&mut self, terminal: TerminalNumber, key: &Key) {
        if sends_the_line(key) {
            self.person.sent_the_line_in(terminal);
        } else if begins_a_line(key, self.forms_of(terminal)) {
            self.person.begins_a_line_in(terminal, self.now);
        }
    }

    pub(super) fn is_the_person_busy(&self) -> bool {
        self.has_a_question()
            || self.app.takes_input()
                && (self.is_an_act_going_on() || self.end_of_an_act().is_some())
    }

    fn is_an_act_going_on(&self) -> bool {
        self.pointing.holds_a_button()
            || self.typing.is_composing()
            || self.is_a_menu_open_or_asked_for()
            || self.a_question_or_field_takes_the_keys()
    }

    pub(super) fn end_of_an_act(&self) -> Option<Instant> {
        let pause = self.person.end_of_the_pause();
        let line = self.person.end_of_the_line_in(self.focused_terminal());
        let ends = [pause, line].into_iter().flatten();
        ends.filter(|end| self.now < *end).max()
    }

    pub(super) fn person_at_the_window(&self) -> PersonAtTheWindow {
        PersonAtTheWindow {
            is_busy: self.is_the_person_busy(),
            shown_tab_that_waits: self
                .shown_tab_that_waits(&self.configuration.runtime.view().tabs),
            terminals_with_a_line: self.person.terminals_with_a_line(self.now),
        }
    }
}
