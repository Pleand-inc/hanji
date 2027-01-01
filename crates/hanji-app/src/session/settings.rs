use hanji_configuration::definitions::Order as Command;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::runtime::Notifications;

use crate::session::Session;

const CLOSES_WHAT_HAS_THE_KEYBOARD: &str = "close-tab";

impl Session {
    pub(super) fn open_or_close_the_settings(&mut self) {
        if self.are_the_settings_open {
            self.close_the_settings();
        } else {
            self.open_the_settings();
        }
    }

    pub(super) fn end_what_goes_on_in_the_window(&mut self) {
        self.close_the_field();
        self.close_the_find_bar();
        self.end_the_composition();
        self.release_every_key();
        self.pointing.drop_what_waits();
        self.pointing.lose_the_releases();
    }

    pub(super) fn take_the_window_from_the_terminals(&mut self) {
        self.close_the_command_palette();
        self.end_what_goes_on_in_the_window();
        self.forget_the_place_of_the_keys();
    }

    pub(super) fn open_the_settings(&mut self) {
        self.take_the_window_from_the_terminals();
        self.are_the_settings_open = true;
        self.app.motion.wake(self.now);
        self.ask_what_macos_allows_for_the_settings();
    }

    pub(super) fn close_the_settings(&mut self) {
        self.are_the_settings_open = false;
    }

    pub(super) fn ask_what_macos_allows_for_the_settings(&mut self) {
        if self.are_the_settings_open {
            self.orders.push(Order::AskWhatMacosAllows);
        }
    }

    pub(super) fn notifications_for_the_settings(&self) -> Option<Notifications> {
        self.are_the_settings_open
            .then(|| self.attention.notifications())
    }

    pub(super) fn the_settings_cover_the_terminals(&self) -> bool {
        let runtime = &self.configuration.runtime;
        let is_being_built =
            runtime.trees().settings.is_none() && (runtime.draws() || runtime.wants_a_frame());
        self.are_the_settings_open && !is_being_built
    }

    pub(super) fn area_of_the_settings(&self) -> Option<Area> {
        let plan = self.laid_out.plan.as_ref()?;
        plan.tree(PartName::Settings)?;
        self.app.place_of_the_terminals
    }

    pub(super) fn closes_the_settings_by(&mut self, order: &Command) -> bool {
        let closes =
            self.are_the_settings_open && order.runs_without_a_value(CLOSES_WHAT_HAS_THE_KEYBOARD);
        if closes {
            self.close_the_settings();
        }
        closes
    }
}
