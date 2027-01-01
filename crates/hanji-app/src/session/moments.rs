use std::collections::VecDeque;
use std::time::{Duration, Instant};

use hanji_configuration::moments::Moment;
use hanji_configuration::pipe::told::{KeyPhase, MousePhase, Told};
use hanji_configuration::view::{TerminalOfATab, ViewedTab};
use hanji_protocol::numbers::TabNumber;

use crate::announcing::{Announcing, AsksFor, what_it_asks_for};
use crate::session::Session;
use crate::session::person::waits_for_an_answer;

const TIME_IN_WHICH_A_KEY_BRINGS_BACK: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct AskingTab {
    tab: TabNumber,
    asks_for: AsksFor,
    functions_that_ran: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct HasTheKeys {
    tab: TabNumber,
    terminal: TerminalOfATab,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ChangedByAMoment {
    from: HasTheKeys,
    at: Instant,
}

impl ChangedByAMoment {
    fn is_over(self, now: Instant) -> bool {
        now >= self.at + TIME_IN_WHICH_A_KEY_BRINGS_BACK
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct Moments {
    announcing: Announcing,
    asking: VecDeque<AskingTab>,
    changed: Option<ChangedByAMoment>,
}

impl Moments {
    pub(super) fn begin_with_what_asks_already(&mut self) {
        *self = Self::default();
    }

    pub(super) fn drop_what_waits(&mut self) {
        self.asking.clear();
    }

    fn take_what_begins_in(&mut self, tabs: &[ViewedTab]) {
        for begun in self.announcing.what_begins_seen_or_not_in(tabs) {
            self.asking
                .retain(|asking| asking.tab != begun.tab || asking.functions_that_ran > 0);
            self.asking.push_back(AskingTab {
                tab: begun.tab,
                asks_for: begun.asks_for,
                functions_that_ran: 0,
            });
        }
    }

    fn note_a_change(&mut self, from: HasTheKeys, now: Instant) {
        let first = self.changed.filter(|changed| !changed.is_over(now));
        self.changed = Some(ChangedByAMoment {
            from: first.map_or(from, |first| first.from),
            at: now,
        });
    }
}

fn is_given_by_a_person(told: &Told) -> bool {
    match told {
        Told::Key(key) => key.phase != KeyPhase::Release,
        Told::Text(_) | Told::Chosen(_) => true,
        Told::Composition(text) => !text.is_empty(),
        Told::Window(_)
        | Told::ModifierKey(_)
        | Told::Mouse(_)
        | Told::Wheel(_)
        | Told::ThePointerLeft
        | Told::Clipboard { .. }
        | Told::Drawn(_)
        | Told::Metrics(_)
        | Told::StartedAgain { .. }
        | Told::Pressed(_)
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

fn is_a_click(told: &Told) -> bool {
    match told {
        Told::Mouse(mouse) => match mouse.phase {
            MousePhase::Press | MousePhase::PressThatActivates => true,
            MousePhase::Release | MousePhase::Drag | MousePhase::Motion => false,
        },
        Told::Pressed(_) | Told::TheNotificationWasClicked(_) => true,
        Told::Window(_)
        | Told::Key(_)
        | Told::ModifierKey(_)
        | Told::Text(_)
        | Told::Composition(_)
        | Told::Wheel(_)
        | Told::ThePointerLeft
        | Told::Chosen(_)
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
        | Told::TheNotificationWasGiven(_)
        | Told::TheFontsOfOneWidth(_)
        | Told::OfTheOtherWindow(_)
        | Told::TheKeysNotTaken(_) => false,
    }
}

impl Session {
    pub(super) fn has_the_keys(&self) -> Option<HasTheKeys> {
        Some(HasTheKeys {
            tab: self.shown?,
            terminal: self.focus(),
        })
    }

    pub(super) fn note_what_a_moment_changed(&mut self, before: Option<HasTheKeys>) {
        let now = self.now;
        if let Some(before) = before.filter(|before| self.has_the_keys() != Some(*before)) {
            self.moments.note_a_change(before, now);
        }
    }

    pub(super) fn note_what_a_moment_closed(&mut self, before: Option<HasTheKeys>) {
        let runtime = &self.configuration.runtime;
        self.note_what_a_moment_changed(
            before.filter(|before| runtime.closes_in_a_moment(before.tab, before.terminal)),
        );
    }

    pub(super) fn loses_what_a_person_gave(&mut self, told: &Told) -> bool {
        if is_a_click(told) {
            self.moments.changed = None;
        }
        let now = self.now;
        let changed = self.moments.changed.filter(|changed| !changed.is_over(now));
        let Some(ChangedByAMoment { from, .. }) = changed.filter(|_| is_given_by_a_person(told))
        else {
            return false;
        };
        if self.computer.terminal_of(from.tab, from.terminal).is_none() {
            return true;
        }
        self.moments.changed = None;
        self.go_to_the_tab(from.tab);
        self.give_the_keys_to(from.terminal);
        false
    }

    pub(super) fn note_what_begins_to_ask(&mut self, tabs: &[ViewedTab]) {
        self.person.note_which_agents_wait(tabs);
        self.moments.take_what_begins_in(tabs);
        let runtime = &self.configuration.runtime;
        self.moments.asking.retain(|asking| {
            let functions = runtime.layers().functions_of(asking.asks_for.moment);
            asking.functions_that_ran < functions.len()
        });
    }

    pub(super) fn shown_tab_that_waits(&self, tabs: &[ViewedTab]) -> Option<TabNumber> {
        let shown = self.shown.filter(|_| self.app.takes_input())?;
        let held = tabs.iter().find(|held| held.tab.number == shown)?;
        waits_for_an_answer(held).then_some(shown)
    }

    pub(super) fn is_kept_from(&self, tab: TabNumber) -> bool {
        let waits = self.shown_tab_that_waits(&self.computer.viewed_tabs());
        self.is_the_person_busy() || waits.is_some_and(|shown| shown != tab)
    }

    fn place_of_the_next_to_run(&self, tabs: &[ViewedTab]) -> Option<usize> {
        if self.moments.asking.is_empty()
            || !self.configuration.runtime.can_take_a_function_of_a_moment()
            || self.is_the_person_busy()
        {
            return None;
        }
        let shown = self.shown_tab_that_waits(tabs);
        let mut asking = self.moments.asking.iter();
        asking.position(|asking| shown.is_none_or(|shown| shown == asking.tab))
    }

    pub(super) fn has_a_function_to_start(&self) -> bool {
        !self.moments.asking.is_empty()
            && self
                .place_of_the_next_to_run(&self.computer.viewed_tabs())
                .is_some()
    }

    fn still_asks(&self, asking: AskingTab, tabs: &[ViewedTab]) -> bool {
        let held = tabs.iter().find(|held| held.tab.number == asking.tab);
        held.is_some_and(|held| {
            let was_seen_in_passing = asking.asks_for.moment == Moment::TabDone
                && held.is_seen()
                && self.shown != Some(asking.tab);
            what_it_asks_for(held) == Some(asking.asks_for) && !was_seen_in_passing
        })
    }

    pub(super) fn start_a_function_of_a_moment(&mut self) {
        if self.moments.asking.is_empty() {
            return;
        }
        let tabs = self.computer.viewed_tabs();
        while let Some(place) = self.place_of_the_next_to_run(&tabs)
            && let Some(asking) = self.moments.asking.remove(place)
        {
            let has_started = asking.functions_that_ran > 0;
            if !has_started && !self.still_asks(asking, &tabs) {
                continue;
            }
            let runtime = &mut self.configuration.runtime;
            let functions = runtime.layers().functions_of(asking.asks_for.moment);
            let mut left = functions.into_iter().skip(asking.functions_that_ran);
            let Some(function) = left.next() else {
                continue;
            };
            runtime.run_a_function_of_a_moment(function, asking.tab);
            if left.next().is_some() {
                let goes_on = AskingTab {
                    functions_that_ran: asking.functions_that_ran + 1,
                    ..asking
                };
                self.moments.asking.insert(place, goes_on);
            }
            return;
        }
    }

    pub(super) fn end_of_what_holds_a_function_back(&self) -> Option<Instant> {
        if self.moments.asking.is_empty() {
            return None;
        }
        self.end_of_an_act()
    }
}
