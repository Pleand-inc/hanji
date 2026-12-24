use std::str;

use super::{Place, Terminal};
use crate::link_table::LinkNumber;
use crate::splitting::split_once;

impl Terminal {
    pub(super) fn obey_a_link(&mut self, text: &[u8]) {
        let Some((parameters, address)) = split_once(text, b';') else {
            return;
        };
        self.open_link = None;
        if address.is_empty() {
            return;
        }
        let Ok(address) = str::from_utf8(address) else {
            return;
        };
        let id = id_in(parameters);
        self.open_link = self
            .with_room(|terminal| Ok(terminal.links.begin(id, address)?))
            .flatten();
    }

    pub(super) fn give_the_open_link_to(&mut self, place: Place) {
        self.give_a_link_to(place, self.open_link);
    }

    pub(super) fn give_a_link_to(&mut self, place: Place, link: Option<LinkNumber>) {
        self.with_room(|terminal| {
            terminal
                .row_to_change(place.row)
                .map_or(Ok(()), |row| row.give_a_link(place.column, link))?;
            Ok(())
        });
    }

    #[must_use]
    pub fn link_at(&self, place: Place) -> Option<LinkNumber> {
        self.row(place.row)?
            .link_at(place.column)
            .filter(|link| self.address_of_the_link(*link).is_some())
    }

    #[must_use]
    pub fn address_of_the_link(&self, link: LinkNumber) -> Option<&str> {
        self.links.address_of(link)
    }
}

fn id_in(parameters: &[u8]) -> &[u8] {
    parameters
        .split(|byte| *byte == b':')
        .filter_map(|parameter| parameter.strip_prefix(b"id="))
        .next_back()
        .unwrap_or_default()
}
