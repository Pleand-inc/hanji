#![cfg(test)]

use hanji_protocol::look::{Attribute, Attributes, Look};
use hanji_protocol::numbers::LinkNumber;
use hanji_protocol::row::{Cell, Link, Row, Stretch, Style};

#[test]
fn cells_of_one_style_stand_in_one_stretch() {
    let plain = Style::default();
    let bold = Style {
        look: Look {
            attributes: Attributes::default().with(Attribute::Bold),
            ..Look::default()
        },
        link: None,
    };
    let linked = Style {
        link: Some(LinkNumber(1)),
        ..bold
    };
    let mut row = Row::default();
    for (character, style) in [('a', plain), ('b', plain), ('c', bold), ('d', linked)] {
        row.add(Cell::OneCell(character), style);
    }
    row.add(Cell::Empty, plain);
    let stretch = |style: Style, cells: &[Cell]| Stretch {
        style,
        cells: cells.to_vec(),
    };
    assert_eq!(
        row.stretches,
        [
            stretch(plain, &[Cell::OneCell('a'), Cell::OneCell('b')]),
            stretch(bold, &[Cell::OneCell('c')]),
            stretch(linked, &[Cell::OneCell('d')]),
            stretch(plain, &[Cell::Empty]),
        ]
    );
}

#[test]
fn a_link_has_the_address_that_its_row_holds_for_it() {
    let link = |number: u64, address: &str| Link {
        number: LinkNumber(number),
        address: address.to_owned(),
    };
    let row = Row {
        links: vec![link(1, "https://a"), link(2, "https://b")],
        ..Row::default()
    };
    assert_eq!(row.address_of(LinkNumber(2)), Some("https://b"));
    assert_eq!(row.address_of(LinkNumber(3)), None);
}
