use std::mem;

use hanji_configuration::definitions::Order as Command;
use hanji_configuration::folders::folders_to_start_in;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_configuration::settings::NEW_TAB_FOLDER;

use crate::menus::MenuItem;
use crate::session::Session;
use crate::session::showing::FirstTab;
use crate::session::typing::is_a_plain_enter;

const STARTS_IN_THE_CHOSEN_FOLDER: &str = "start-in-chosen-folder";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct FirstStart {
    may_ask: bool,
    gives_way_to_the_default: bool,
    stood: bool,
}

impl Default for FirstStart {
    fn default() -> Self {
        Self {
            may_ask: true,
            gives_way_to_the_default: false,
            stood: false,
        }
    }
}

impl Session {
    pub(super) fn has_to_ask_for_the_folder(&self) -> bool {
        self.first_start.may_ask
            && !self.first_start.gives_way_to_the_default
            && !self.is_the_quick_terminal()
            && self.shows_this_computer()
    }

    pub(super) fn the_first_start_stands(&self) -> bool {
        self.has_to_ask_for_the_folder()
            && self.has_a_configuration
            && !self.are_the_settings_open
            && !self.elsewhere.has_an_open_panel()
            && !self.app.tells_why_it_has_no_holder()
    }

    pub(super) fn are_the_terminals_covered(&self) -> bool {
        self.the_settings_cover_the_terminals() || self.the_first_start_stands()
    }

    pub(super) fn has_an_open_panel(&self) -> bool {
        self.are_the_settings_open
            || self.the_first_start_stands()
            || self.elsewhere.has_an_open_panel()
    }

    pub(super) fn area_of_the_first_start(&self) -> Option<Area> {
        let window = self
            .app
            .window()
            .filter(|_| self.the_first_start_stands())?;
        Some(Area::at_the_origin(window.size))
    }

    pub(super) fn folders_of_the_first_start(&self) -> Option<Vec<String>> {
        self.the_first_start_stands()
            .then(|| folders_to_start_in(self.used_folders.last_first()))
    }

    pub(super) fn ask_by_the_configuration_in_force(&mut self) {
        let runtime = &self.configuration.runtime;
        let is_settled = runtime.layers().a_file_sets(NEW_TAB_FOLDER)
            || runtime.did_the_files_fail_at_the_start();
        self.first_start.may_ask &= !is_settled;
        self.first_start.gives_way_to_the_default = runtime.is_the_default_chosen();
    }

    pub(super) fn ask_no_more_for_the_folder(&mut self) {
        self.first_start.may_ask = false;
    }

    pub(super) fn start_in(&mut self, folder: String, is_kept: bool) {
        self.ask_no_more_for_the_folder();
        if !is_kept || self.left_to_begin.first_tab.is_some() {
            self.left_to_begin.first_tab = Some(FirstTab::In(folder));
        }
    }

    pub(super) fn follow_the_first_start(&mut self) {
        let stands = self.the_first_start_stands();
        let stood = mem::replace(&mut self.first_start.stood, stands);
        if stands && !stood {
            self.end_the_drag_of_a_tab();
            self.take_the_window_from_the_terminals();
            self.laid_out.waits_for_the_trees = true;
        }
    }

    pub(super) fn press_in_the_first_start(&mut self, key: &Key) {
        if self.presses_the_reached_place_by(key) {
            if is_a_plain_enter(key) {
                self.forget_the_place_of_the_keys();
            }
            return;
        }
        let runtime = &mut self.configuration.runtime;
        if is_a_plain_enter(key) {
            runtime.run(Command {
                command: STARTS_IN_THE_CHOSEN_FOLDER.to_owned(),
                arguments: Vec::new(),
            });
        } else if key.modifiers.hold(Modifier::Command)
            && !runtime.binds(key)
            && let Some(item) = MenuItem::at(key)
        {
            self.choose(item);
        }
    }
}
