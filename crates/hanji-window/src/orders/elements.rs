use hanji_configuration::pipe::elements::{CellPlace, Element, ElementKind, TextOfATerminal};
use hanji_configuration::pipe::fault::Fault;
use hanji_configuration::pipe::fields::{
    byte, flag, number_of_2_bytes, number_of_4_bytes, size, text,
};

use super::list;
use super::pictures::{area, clusters};

pub fn element(rest: &mut &[u8]) -> Result<Element, Fault> {
    Ok(Element {
        number: number_of_4_bytes(rest)?,
        list: Some(number_of_4_bytes(rest)?).filter(|list| *list != 0),
        area: area(rest)?,
        label: text(rest)?,
        has_a_menu: flag(rest)?,
        kind: kind(rest)?,
    })
}

fn kind(rest: &mut &[u8]) -> Result<ElementKind, Fault> {
    match byte(rest)? {
        1 => Ok(ElementKind::List),
        2 => Ok(ElementKind::EntryOfAList {
            is_selected: flag(rest)?,
        }),
        3 => Ok(ElementKind::Button),
        4 => Ok(ElementKind::Text),
        5 => Ok(ElementKind::Terminal(TextOfATerminal {
            cell: size(rest)?,
            is_focused: flag(rest)?,
            start: place(rest)?,
            end: place(rest)?,
            rows: list(rest, clusters)?,
        })),
        other => Err(Fault::NotAValue(other)),
    }
}

fn place(rest: &mut &[u8]) -> Result<CellPlace, Fault> {
    Ok(CellPlace {
        row: number_of_2_bytes(rest)?,
        column: number_of_2_bytes(rest)?,
    })
}
