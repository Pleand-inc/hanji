use super::{
    Link, LinkTable, MOST_BYTES_OF_AN_ADDRESS, MOST_BYTES_OF_AN_ID, MOST_LINKS,
    holds_a_control_character,
};
use crate::refusal::Refusal;
use crate::state::{
    PartOfTheState, StateWriter, bytes_of_at_most, count_of_at_most, demand, line_of_at_most,
};

impl PartOfTheState for Link {
    fn write_to(&self, state: &mut StateWriter) {
        state.put_with_the_length(&self.id);
        state.put_with_the_length(self.address.as_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let id = bytes_of_at_most(state, MOST_BYTES_OF_AN_ID)?;
        demand(!holds_a_control_character(&id))?;
        let address = line_of_at_most(state, MOST_BYTES_OF_AN_ADDRESS)?;
        demand(!address.is_empty())?;
        Ok(Self { id, address })
    }
}

impl PartOfTheState for LinkTable {
    fn write_to(&self, state: &mut StateWriter) {
        self.number_before_the_oldest().write_to(state);
        state.put_a_count(self.links.len());
        for link in &self.links {
            link.write_to(state);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let mut table = Self {
            count_of_all_that_began: u64::read_from(state)?,
            ..Self::default()
        };
        for _ in 0..count_of_at_most(state, MOST_LINKS)? {
            let link = Link::read_from(state)?;
            let is_another =
                link.id.is_empty() || table.number_of(&link.id, &link.address).is_none();
            demand(is_another && table.has_room_for(&link))?;
            table.make_room_for_one()?;
            table.add(link);
        }
        Ok(table)
    }
}
