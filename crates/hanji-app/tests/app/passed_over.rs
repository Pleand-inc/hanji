#![cfg(test)]

use hanji_app::pipe::passed_over::answer_to_an_order_that_is_passed_over;
use hanji_configuration::pipe::order::{FolderPanel, Order};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Clipboard, Told};

#[test]
fn an_order_that_the_app_waits_for_is_answered_with_nothing() {
    let panel = FolderPanel {
        number: 3,
        text: String::new(),
        button: String::new(),
        begins_at: String::new(),
    };
    for (order, answer) in [
        (
            Order::ReadTheClipboard {
                question: 1,
                most_bytes: 10,
            },
            Told::Clipboard {
                question: 1,
                holds: Clipboard::NeitherTextNorFiles,
            },
        ),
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
fn an_order_that_nothing_waits_for_gets_no_answer() {
    assert_eq!(answer_to_an_order_that_is_passed_over(&Order::End), None);
}
