use hanji_configuration::pipe::order::Order;
use hanji_configuration::view::TerminalOfATab;

use crate::session::Session;

impl Session {
    pub(super) fn may_look_at_the_shown_tab(&self) -> bool {
        self.app.takes_input() && !self.are_the_settings_open && !self.the_first_start_stands()
    }

    pub(super) fn call_for_the_person(&mut self) {
        let shown = self.shown.filter(|_| self.may_look_at_the_shown_tab());
        self.attention.look_at(shown, self.now);
        let tabs = self.computer.viewed_tabs();
        if self.computer.has_told_every_agent() {
            self.note_what_begins_to_ask(&tabs);
        }
        let begun = if self.computer.has_told_its_tabs() && self.knows_every_agent() {
            self.announcing.what_begins_in(&tabs)
        } else {
            Vec::new()
        };
        self.attention
            .end_the_calls_but(|tab| self.announcing.asks(tab));
        let options = &self.configuration.runtime.layers().options;
        let calls_are_on = options.notifications == Some(true);
        if !calls_are_on {
            self.attention.end_every_call();
        }
        for one in begun {
            self.orders.push(Order::Announce(one.sentence()));
            if calls_are_on {
                self.attention.call_for(one, self.now);
            }
        }
        self.orders.extend(self.attention.orders_due());
    }

    pub(super) fn go_to_the_tab_that_called(&mut self, number: u32) {
        let Some(tab) = self
            .attention
            .tab_of(number)
            .filter(|tab| self.computer.tab(*tab).is_some())
        else {
            return;
        };
        self.close_what_is_open();
        self.close_the_field();
        self.close_the_command_palette();
        self.close_the_find_bar();
        if let Some(others) = self.elsewhere.others_mut() {
            others.close();
        }
        self.go_to_the_tab(tab);
        self.give_the_keys_to(TerminalOfATab::Agent);
    }
}
