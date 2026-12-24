use super::{CursorLook, Numbering, Place, ScreenInUse, Terminal};

#[derive(Clone, Copy, Debug)]
pub struct Picture {
    pub number: u64,
    pub screen: ScreenInUse,
    pub cursor: Place,
    pub cursor_look: CursorLook,
    pub numbering: Numbering,
    pub end_of_the_history: u64,
    pub last_row_of_the_history_goes_on: bool,
}

impl Terminal {
    fn present_picture(&self) -> Picture {
        Picture {
            number: self.number_of_the_last_change,
            screen: self.in_use,
            cursor: self.cursor.place,
            cursor_look: self.cursor_look,
            numbering: self.history.numbering(),
            end_of_the_history: self.history.number_after_the_last_row(),
            last_row_of_the_history_goes_on: self.history.last_row_goes_on(),
        }
    }

    pub(super) fn picture_to_read(&self) -> Picture {
        self.held_picture.unwrap_or_else(|| self.present_picture())
    }

    pub(super) fn begin_another_number(&mut self) {
        self.number_of_the_last_change += 1;
        for screen in [&mut self.main, &mut self.alternate] {
            screen
                .grid
                .number_the_changes(self.number_of_the_last_change);
        }
    }

    pub(super) fn begin_a_picture(&mut self) {
        self.let_a_lost_picture_go();
        if self.held_picture.is_some() {
            return;
        }
        let picture = self.present_picture();
        let is_held = self
            .with_room(|terminal| Ok(terminal.screen_mut().grid.begin_to_hold()?))
            .is_some();
        if is_held {
            self.held_picture = Some(picture);
            self.begin_another_number();
        }
    }

    pub fn end_the_picture(&mut self) {
        self.let_a_lost_picture_go();
        if let Some(picture) = self.held_picture.take() {
            self.screen_named_mut(picture.screen).grid.end_the_hold();
            self.looks.note_that_a_look_may_be_unused();
        }
    }

    pub(super) fn let_a_lost_picture_go(&mut self) {
        if self.held_picture.is_some() && !self.holds_a_picture() {
            self.held_picture = None;
            self.lacked_memory = true;
            self.looks.note_that_a_look_may_be_unused();
        }
    }

    pub(super) fn holds_a_picture(&self) -> bool {
        self.held_picture
            .is_some_and(|picture| self.screen_named(picture.screen).grid.is_held())
    }

    #[must_use]
    pub fn number_of_the_held_picture(&self) -> Option<u64> {
        self.held_picture.map(|picture| picture.number)
    }
}
