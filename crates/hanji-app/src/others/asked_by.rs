use crate::others::Others;
use crate::others::adding::Adding;
use crate::others::joining::Entering;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AskedBy {
    #[default]
    TheWindow,
    ACommand,
}

impl Others {
    pub(super) fn on_behalf_of(&mut self, asked_by: AskedBy, does: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.asked_by, asked_by);
        does(self);
        self.asked_by = before;
    }

    pub(super) fn keep_what_the_window_shows_of_its_pairings(&mut self) {
        let is_of_the_window = |asked_by: AskedBy| asked_by == AskedBy::TheWindow;
        let adding = self
            .adding
            .take_if(|adding| is_of_the_window(adding.asked_by));
        if adding.is_some() {
            self.adding_left_in_the_window = adding;
        }
        let entering = self
            .entering
            .take_if(|entering| is_of_the_window(entering.asked_by));
        if entering.is_some() {
            self.entering_left_in_the_window = entering;
        }
    }

    pub(super) fn the_window_starts_a_pairing(&mut self) {
        if self.asked_by == AskedBy::TheWindow {
            self.the_window_takes_over();
            self.adding_left_in_the_window = None;
            self.entering_left_in_the_window = None;
        }
    }

    pub(super) fn adding_in_the_window(&self) -> Option<&Adding> {
        self.adding
            .as_ref()
            .filter(|adding| adding.asked_by == AskedBy::TheWindow)
            .or(self.adding_left_in_the_window.as_ref())
    }

    pub(super) fn entering_in_the_window(&self) -> Option<&Entering> {
        self.entering
            .as_ref()
            .filter(|entering| entering.asked_by == AskedBy::TheWindow)
            .or(self.entering_left_in_the_window.as_ref())
    }
}
