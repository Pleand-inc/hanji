use hanji_lisp::{Data, Kind};

use crate::configuration::complaint::{Complaint, found};
use crate::configuration::definitions::Order;
use crate::configuration::offers::MOST_BYTES_OF_A_TEXT_IN_A_TREE;
use crate::configuration::sheet::order_in;

pub const MOST_ENTRIES: usize = 64;
const LINE: &str = ":line";
const AN_ENTRY: &str = "`:line`, or a list of the text of an item, the name of a command and its \
                        arguments, such as `(list \"탭 닫기\" 'close-tab 1)`";

#[derive(Clone, PartialEq, Debug)]
pub enum MenuEntry {
    Item { text: String, order: Order },
    Line,
}

impl MenuEntry {
    fn of(data: &Data) -> Result<Self, Complaint> {
        if matches!(data, Data::Symbol(word) if word == LINE) {
            return Ok(Self::Line);
        }
        let wrong = || {
            Complaint::new(Kind::Type, "an entry of a menu takes no such value")
                .expecting(AN_ENTRY)
                .finding(found(data))
        };
        let Data::List(items) = data else {
            return Err(wrong());
        };
        let Some((Data::Text(text), order)) = items.split_first() else {
            return Err(wrong());
        };
        if !matches!(order.first(), Some(Data::Symbol(_))) {
            return Err(wrong());
        }
        if text.len() > MOST_BYTES_OF_A_TEXT_IN_A_TREE {
            return Err(
                Complaint::new(Kind::Value, "the text of an item of a menu is too long")
                    .expecting("a string of at most 4 KiB")
                    .finding("a longer one"),
            );
        }
        Ok(Self::Item {
            text: text.clone(),
            order: order_in(&Data::List(order.to_vec()))?,
        })
    }
}

pub fn entries_in(data: &Data) -> Result<Vec<MenuEntry>, Complaint> {
    let Data::List(entries) = data else {
        return Err(
            Complaint::new(Kind::Type, "a menu takes a list of its entries")
                .expecting("a list of 1 to 64 entries")
                .finding(found(data)),
        );
    };
    if entries.is_empty() || entries.len() > MOST_ENTRIES {
        return Err(
            Complaint::new(Kind::Value, "a menu takes no such count of entries")
                .expecting("a list of 1 to 64 entries")
                .finding(format!("a list of {}", entries.len())),
        );
    }
    entries.iter().map(MenuEntry::of).collect()
}
