#![cfg(test)]

use hanji_app::pipe::passed_over::answer_to_an_order_that_is_passed_over;
use hanji_configuration::pipe::order::{FolderPanel, Order};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::Told;

#[test]
fn an_order_that_the_app_waits_for_and_the_window_passes_over_is_answered_with_nothing() {
    let panel = FolderPanel {
        number: 3,
        text: String::new(),
        button: String::new(),
        begins_at: String::new(),
    };
    for (order, answer) in [
        (
            Order::OpenAMenu {
                number: 2,
                point: Point::default(),
                lines: Vec::new(),
            },
            Told::TheMenuEnded {
                number: 2,
                chosen_line: None,
            },
        ),
        (
            Order::OpenTheFolderPanel(panel),
            Told::TheFolderPanelEnded {
                number: 3,
                folder: None,
            },
        ),
        (
            Order::AskForTheFontsOfOneWidth,
            Told::TheFontsOfOneWidth(Vec::new()),
        ),
    ] {
        assert_eq!(answer_to_an_order_that_is_passed_over(&order), Some(answer));
    }
}

#[test]
fn the_order_to_read_the_clipboard_is_left_to_the_window() {
    let order = Order::ReadTheClipboard {
        question: 1,
        most_bytes: 10,
    };
    assert_eq!(answer_to_an_order_that_is_passed_over(&order), None);
}

#[test]
fn an_order_that_nothing_waits_for_gets_no_answer() {
    assert_eq!(answer_to_an_order_that_is_passed_over(&Order::End), None);
}
