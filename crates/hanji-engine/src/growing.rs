use std::collections::TryReserveError;

#[derive(Clone, Copy, Debug)]
pub struct Growth {
    pub fewest: usize,
    pub most: usize,
}

impl Growth {
    pub fn after(self, length: usize) -> usize {
        length
            .max(self.fewest)
            .min(self.most.saturating_sub(length))
            .max(1)
    }
}

pub fn make_room_for_one<Item>(
    items: &mut Vec<Item>,
    growth: Growth,
) -> Result<(), TryReserveError> {
    if items.len() < items.capacity() {
        return Ok(());
    }
    items.try_reserve_exact(growth.after(items.len()))
}

#[cfg(test)]
mod tests {
    use super::Growth;

    #[test]
    fn a_list_doubles_from_its_fewest_places_and_ends_at_its_most() {
        let growth = Growth {
            fewest: 16,
            most: 100,
        };
        let mut length = 0;
        let mut lengths = Vec::new();
        while length < growth.most {
            length += growth.after(length);
            lengths.push(length);
        }
        assert_eq!(lengths, [16, 32, 64, 100]);
    }
}
