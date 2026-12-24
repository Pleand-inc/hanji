use super::{LookNumber, LookTable, MOST_LOOKS_BESIDE_THE_DEFAULT, hash_of, hash_of_the_look_in};
use crate::look::Look;
use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter, count_of_at_most, demand};

impl LookTable {
    fn numbered_looks(&self) -> impl Iterator<Item = (LookNumber, Look)> {
        self.looks
            .iter()
            .zip(1..)
            .filter_map(|(look, number)| Some((LookNumber(number), (*look)?)))
    }

    fn put_back(&mut self, number: LookNumber, look: Look) -> Result<(), Refusal> {
        demand(look != Look::default() && self.number_that_stands_for(look).is_none())?;
        let place = number.place().ok_or(Refusal::NotTaken)?;
        self.numbers
            .make_room_for_one(|number| hash_of_the_look_in(&self.looks, number))?;
        let kept = self.looks.get_mut(place).ok_or(Refusal::NotTaken)?;
        *kept = Some(look);
        self.numbers.put(hash_of(look), number.0);
        Ok(())
    }
}

impl PartOfTheState for LookTable {
    fn write_to(&self, state: &mut StateWriter) {
        let last = self.numbered_looks().last();
        state.put_a_count(last.map_or(0, |(number, _)| number.index()));
        state.put_a_count(self.numbers.count());
        for (number, look) in self.numbered_looks() {
            number.write_to(state);
            look.write_to(state);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let count_of_places = count_of_at_most(state, MOST_LOOKS_BESIDE_THE_DEFAULT)?;
        let count = count_of_at_most(state, count_of_places)?;
        let mut table = Self::default();
        table.looks.try_reserve_exact(count_of_places)?;
        table.looks.resize(count_of_places, None);
        table
            .last_lines_of_the_history
            .try_reserve_exact(count_of_places)?;
        table.last_lines_of_the_history.resize(count_of_places, 0);
        let mut last = LookNumber::DEFAULT;
        for _ in 0..count {
            let number = LookNumber::read_from(state)?;
            demand(last.0 < number.0)?;
            table.put_back(number, Look::read_from(state)?)?;
            last = number;
        }
        demand(last.index() == count_of_places)?;
        Ok(table)
    }
}
