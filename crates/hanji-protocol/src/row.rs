use serde::{Deserialize, Serialize};

use crate::body::count_of_bytes;
use crate::fault::NotWritten;
use crate::look::Look;
use crate::numbers::LinkNumber;

const BYTES_THAT_THE_COUNT_OF_LINKS_CAN_GROW_BY: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Cell {
    Empty,
    OneCell(char),
    FirstOfTwo(char),
    SecondOfTwo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Style {
    pub look: Look,
    pub link: Option<LinkNumber>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Stretch {
    pub style: Style,
    pub cells: Vec<Cell>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FurtherPoints {
    pub column: u16,
    pub points: Vec<char>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Link {
    pub number: LinkNumber,
    pub address: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Row {
    pub stretches: Vec<Stretch>,
    pub further_points: Vec<FurtherPoints>,
    pub links: Vec<Link>,
    pub ends_softly: bool,
}

impl Row {
    pub fn add(&mut self, cell: Cell, style: Style) {
        match self.stretches.last_mut() {
            Some(stretch) if stretch.style == style => stretch.cells.push(cell),
            Some(_) | None => self.stretches.push(Stretch {
                style,
                cells: vec![cell],
            }),
        }
    }

    #[must_use]
    pub fn address_of(&self, link: LinkNumber) -> Option<&str> {
        self.links
            .iter()
            .find(|known| known.number == link)
            .map(|known| known.address.as_str())
    }

    pub(crate) fn with_the_links_that_fit(mut self, most_bytes: usize) -> Result<Self, NotWritten> {
        let links = std::mem::take(&mut self.links);
        let mut used = count_of_bytes(&self)? + BYTES_THAT_THE_COUNT_OF_LINKS_CAN_GROW_BY;
        for link in links {
            let more = count_of_bytes(&link)?;
            if used + more <= most_bytes {
                used += more;
                self.links.push(link);
            }
        }
        Ok(self)
    }
}
