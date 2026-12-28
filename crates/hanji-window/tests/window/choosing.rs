#![cfg(test)]

use hanji_configuration::pipe::order::FolderPanel;
use hanji_configuration::pipe::shape::Point;
use hanji_window::choosing::{
    Errand, Menu, ToOpen, line_of_the_item, number_of_the_item_at, text_of_an_item,
    what_waits_after,
};
use hanji_window::pixel::nearest_pixel_to;

fn menu(number: u32) -> ToOpen {
    ToOpen::Menu(Menu {
        number,
        corner: (1, 2),
        lines: Vec::new(),
    })
}

fn panel(number: u32) -> ToOpen {
    ToOpen::FolderPanel(FolderPanel {
        number,
        text: String::new(),
        button: String::new(),
        begins_at: String::new(),
    })
}

#[test]
fn what_was_asked_for_last_waits_until_an_errand_closes_it() {
    let open = |what: ToOpen| Errand::Open(what);
    assert_eq!(what_waits_after([]), None);
    assert_eq!(
        what_waits_after([open(menu(1)), open(panel(2))]),
        Some(panel(2))
    );
    for what in [menu(3), panel(3)] {
        let left = [open(what.clone()), Errand::Close { number: 2 }];
        assert_eq!(what_waits_after(left), Some(what.clone()));
        let closed = [open(what), Errand::Close { number: 3 }];
        assert_eq!(what_waits_after(closed), None);
    }
    let opened_after_the_close = [open(menu(4)), Errand::Close { number: 4 }, open(menu(5))];
    assert_eq!(what_waits_after(opened_after_the_close), Some(menu(5)));
}

#[test]
fn the_text_of_an_item_underlines_no_letter_and_holds_no_second_column() {
    assert_eq!(text_of_an_item("R&D\t폴더"), "R&&D 폴더");
}

#[test]
fn an_item_has_a_number_that_gives_its_line_and_nothing_chosen_gives_none() {
    for index in [0_u16, 7, u16::MAX - 1] {
        let number = number_of_the_item_at(index.into()).unwrap();
        assert_ne!(number, 0);
        assert_eq!(line_of_the_item(number.into()), Some(index.into()));
    }
    assert_eq!(number_of_the_item_at(u16::MAX.into()), None);
    assert_eq!(line_of_the_item(0), None);
    assert_eq!(line_of_the_item(-1), None);
}

#[test]
fn a_menu_stands_at_the_pixel_nearest_to_its_point() {
    let point = Point { x: 10.4, y: 20.4 };
    assert_eq!(nearest_pixel_to(point, 1.0), (10, 20));
    assert_eq!(nearest_pixel_to(point, 1.5), (16, 31));
}
