use std::time::Duration;

use super::beginning::VERSION;
use super::engine::Engine;
use super::failure::Failure;
use super::holder::{Going, Holder};
use crate::log::Event;

const LONGEST_END_OF_THE_PROGRAMS: Duration = Duration::from_secs(7);
const LONGEST_END_OF_THE_DISK: Duration = Duration::from_millis(500);

impl<E: Engine> Holder<E> {
    pub fn serve(mut self) -> Result<(), Failure> {
        loop {
            match self.turn() {
                Ok(Going::On) => {}
                Ok(Going::ToItsEnd) => {
                    self.end(0);
                    return Ok(());
                }
                Err(failure) => {
                    if let Some(event) = failure.event() {
                        self.log.write(event);
                    }
                    self.end(1);
                    return Err(failure);
                }
            }
        }
    }

    pub(super) fn begin_its_end(&mut self) {
        if self.ends_by.is_some() {
            return;
        }
        self.break_the_handover_off();
        self.ends_by = Some(self.now + LONGEST_END_OF_THE_PROGRAMS);
        let reaction = self.tabs.holder_is_told_to_end(self.now);
        self.react(reaction);
        self.saves.something_changed();
        self.programs.close_all(self.now);
        self.awake.let_everything_go();
    }

    pub(super) fn has_ended(&self) -> bool {
        self.ends_by.is_some_and(|until| {
            let programs_ended =
                self.programs.pseudo_terminals() == 0 && self.programs.is_settled();
            programs_ended || self.now >= until
        })
    }

    pub fn end(mut self, status: u8) {
        self.give_what_changed_to_the_disk();
        self.door_for_viewers.close();
        self.close_the_door_for_apps();
        let all_that_leave = self.takes_leave_of_all();
        self.log.write(Event::HolderEnded {
            version: VERSION,
            status,
        });
        self.keeping
            .end(LONGEST_END_OF_THE_DISK)
            .unwrap_or_else(drop);
        drop(self.lock);
        for leaving in all_that_leave {
            leaving.line.close_once_it_has_sent(leaving.until);
        }
    }
}
