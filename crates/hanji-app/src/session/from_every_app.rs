use hanji_configuration::pipe::order::{Act, KeyFromEveryApp, Order};
use hanji_configuration::pipe::told::KeysNotTaken;
use hanji_configuration::sentences::{of_keys_of_other_programs, of_keys_without_use};

use crate::notices::{LastingState, Notices};
use crate::session::Session;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct KeysFromEveryApp {
    asked_for: Vec<KeyFromEveryApp>,
    not_taken: KeysNotTaken,
}

fn follow(
    (notices, state): (&mut Notices, LastingState),
    [before, now]: [&[String]; 2],
    sentence_of: impl Fn(&[String]) -> String,
) {
    if now.is_empty() {
        notices.tell_that_it_ended(state);
    } else if now != before {
        notices.tell_that_it_failed_again(state, sentence_of(now));
    }
}

impl Session {
    pub(super) fn have_the_quick_terminal_use_its_options(&mut self) {
        let layers = self.configuration.runtime.layers();
        let options = Some(layers.options.of_the_quick_terminal());
        if self.is_the_quick_terminal() || options == self.options_of_the_quick_terminal {
            return;
        }
        self.orders
            .extend(options.map(Order::UseTheQuickTerminalOptions));
        self.options_of_the_quick_terminal = options;
    }

    pub(super) fn have_the_keys_taken_from_every_app(&mut self) {
        let keys = self.configuration.runtime.layers().keys_from_every_app();
        if self.is_the_quick_terminal() || keys == self.keys_from_every_app.asked_for {
            return;
        }
        self.orders
            .push(Order::TakeTheKeysFromEveryApp(keys.clone()));
        self.keys_from_every_app.asked_for = keys;
    }

    pub(super) fn tell_of_the_keys_not_taken(&mut self, now: KeysNotTaken) {
        let notices = &mut self.app.notices;
        let before = &self.keys_from_every_app.not_taken;
        follow(
            (notices, LastingState::KeyOfAnotherProgram),
            [&before.of_other_programs, &now.of_other_programs],
            of_keys_of_other_programs,
        );
        follow(
            (notices, LastingState::KeyWithoutUse),
            [&before.without_use, &now.without_use],
            of_keys_without_use,
        );
        self.keys_from_every_app.not_taken = now;
    }

    pub(super) fn show_or_hide_the_quick_terminal(&mut self) {
        self.orders
            .push(Order::Act(Act::ShowOrHideTheQuickTerminal));
    }
}
