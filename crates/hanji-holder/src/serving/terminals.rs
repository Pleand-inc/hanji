use std::collections::BTreeMap;
use std::time::Instant;

use hanji_engine::terminal::ViewerColors;
use hanji_protocol::numbers::TerminalNumber;

use super::engine::Engine;
use super::kept_engine::KeptEngine;
use crate::programs::Room;
use crate::tabs::StartFailure;

#[derive(Debug)]
pub struct Terminals<E> {
    pub(super) in_place: BTreeMap<TerminalNumber, KeptEngine<E>>,
    of_a_start: BTreeMap<TerminalNumber, KeptEngine<E>>,
    pub(super) number_of_the_last_engine: u64,
    pub(super) colors: ViewerColors,
}

impl<E: Engine> Terminals<E> {
    pub fn whose_engines_are_numbered_after(number: u64) -> Self {
        Self {
            in_place: BTreeMap::new(),
            of_a_start: BTreeMap::new(),
            number_of_the_last_engine: number,
            colors: ViewerColors::default(),
        }
    }

    fn next_number(&mut self) -> u64 {
        self.number_of_the_last_engine = self.number_of_the_last_engine.wrapping_add(1);
        self.number_of_the_last_engine
    }

    pub fn begin(&mut self, terminal: TerminalNumber, room: Room) -> Result<(), StartFailure> {
        let engine = KeptEngine::begin(self.next_number(), room, self.colors)?;
        self.of_a_start.insert(terminal, engine);
        Ok(())
    }

    pub fn start_succeeded(&mut self, terminal: TerminalNumber) {
        if let Some(engine) = self.of_a_start.remove(&terminal) {
            self.in_place.insert(terminal, engine);
        }
    }

    pub fn start_failed(&mut self, terminal: TerminalNumber) {
        self.of_a_start.remove(&terminal);
    }

    pub fn close(&mut self, terminal: TerminalNumber) {
        self.of_a_start.remove(&terminal);
        self.in_place.remove(&terminal);
    }

    pub fn is_starting(&self, terminal: TerminalNumber) -> bool {
        self.of_a_start.contains_key(&terminal)
    }

    pub fn in_place(&self, terminal: TerminalNumber) -> Option<&KeptEngine<E>> {
        self.in_place.get(&terminal)
    }

    pub fn in_place_mut(&mut self, terminal: TerminalNumber) -> Option<&mut KeptEngine<E>> {
        self.in_place.get_mut(&terminal)
    }

    pub fn that_takes_the_output_of(
        &mut self,
        terminal: TerminalNumber,
    ) -> Option<&mut KeptEngine<E>> {
        self.of_a_start
            .get_mut(&terminal)
            .or_else(|| self.in_place.get_mut(&terminal))
    }

    pub fn make_a_missing_engine(&mut self, terminal: TerminalNumber) {
        let is_missing = self
            .that_takes_the_output_of(terminal)
            .is_some_and(|engine| !engine.is_there());
        if is_missing {
            let number = self.next_number();
            let colors = self.colors;
            if let Some(engine) = self.that_takes_the_output_of(terminal) {
                engine.begin_anew(number, colors);
            }
        }
    }

    #[cfg(unix)]
    pub fn begin_anew_after_a_lost_screen(&mut self, terminal: TerminalNumber) -> Option<Room> {
        let number = self.next_number();
        let colors = self.colors;
        let engine = self.in_place_mut(terminal)?;
        engine.begin_anew(number, colors);
        Some(engine.room_that_makes_the_program_draw())
    }

    pub fn replace_the_engine_that_failed(
        &mut self,
        terminal: TerminalNumber,
        now: Instant,
    ) -> Option<Room> {
        let number = self.next_number();
        let colors = self.colors;
        let engine = self.that_takes_the_output_of(terminal)?;
        let is_to_draw = engine.failed(now);
        engine.begin_anew(number, colors);
        is_to_draw.then(|| engine.room_that_makes_the_program_draw())
    }

    fn each_with<Failure>(
        &mut self,
        work: impl Fn(&mut KeptEngine<E>) -> Result<(), Failure>,
    ) -> Vec<TerminalNumber> {
        self.in_place
            .iter_mut()
            .chain(&mut self.of_a_start)
            .filter_map(|(terminal, engine)| work(engine).is_err().then_some(*terminal))
            .collect()
    }

    pub fn set_the_colors(&mut self, colors: ViewerColors) -> Vec<TerminalNumber> {
        self.colors = colors;
        self.each_with(|engine| engine.set_the_colors(colors))
    }

    pub fn time_passed(&mut self, now: Instant) -> Vec<TerminalNumber> {
        self.each_with(|engine| engine.time_passed(now))
    }

    pub fn wakes_at(&self) -> Option<Instant> {
        self.in_place
            .values()
            .chain(self.of_a_start.values())
            .filter_map(KeptEngine::wakes_at)
            .min()
    }
}
