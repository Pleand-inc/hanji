#![cfg(test)]

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::elements::{CellPlace, Element, ElementKind, TextOfATerminal};
use hanji_configuration::pipe::fault::NotWritten;
use hanji_configuration::pipe::order::{
    Act, BoundKey, BoundTo, FolderPanel, FontOrder, KeyFromEveryApp, KeyRules, LineToChoose, Menu,
    MenuEntry, MenuLine, Notification, OpeningOfTheWindow, Order, ShapeOfTheMouse,
};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::Modifiers;
use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge, QuickTerminalOptions};

use crate::world::clusters;

const TWO: [u8; 4] = [0, 0, 0, 0x40];
const HALF: [u8; 4] = [0, 0, 0, 0x3F];
const HANGUL: [u8; 7] = [3, 0, 0, 0, 0xED, 0x95, 0x9C];
const SEVEN: [u8; 4] = [7, 0, 0, 0];

fn kind_and_body(order: &Order) -> Vec<u8> {
    let message = order.message().unwrap();
    let (length, rest) = message.split_first_chunk().unwrap();
    assert_eq!(
        usize::try_from(u32::from_le_bytes(*length)).unwrap(),
        rest.len()
    );
    rest.to_vec()
}

#[test]
fn the_fonts_are_written_with_their_number_size_and_families() {
    let order = Order::UseFonts(FontOrder {
        number: 7,
        size: 2.0,
        families: vec!["한".to_owned()],
    });
    let expected = [&[2], &SEVEN[..], &TWO, &[1, 0], &HANGUL].concat();
    assert_eq!(kind_and_body(&order), expected);
}

#[test]
fn the_rules_of_the_keys_are_written() {
    let order = Order::UseKeyRules(KeyRules {
        every_key_goes_to_the_app: false,
        option_is_alt: true,
        bound: vec![
            BoundKey {
                is_with_shift: true,
                is_with_option: false,
                key: BoundTo::Code(258),
            },
            BoundKey {
                is_with_shift: false,
                is_with_option: true,
                key: BoundTo::Sign("한".to_owned()),
            },
        ],
    });
    let expected = [&[3, 0, 1, 2, 0, 1, 0, 0, 2, 1, 0, 1, 1][..], &HANGUL].concat();
    assert_eq!(kind_and_body(&order), expected);
}

#[test]
fn the_keys_from_every_app_are_written_with_their_text_and_modifiers() {
    let order = Order::TakeTheKeysFromEveryApp(vec![
        KeyFromEveryApp {
            written: "한".to_owned(),
            modifiers: Modifiers(0x0C_0000),
            key: BoundTo::Code(36),
        },
        KeyFromEveryApp {
            written: "한".to_owned(),
            modifiers: Modifiers(7),
            key: BoundTo::Sign("한".to_owned()),
        },
    ]);
    let expected = [
        &[26, 2, 0][..],
        &HANGUL,
        &[0, 0, 0x0C, 0, 0, 36, 0],
        &HANGUL,
        &SEVEN,
        &[1],
        &HANGUL,
    ];
    assert_eq!(kind_and_body(&order), expected.concat());
}

#[test]
fn a_menu_is_written_with_its_lines() {
    let order = Order::ShowMenus(vec![Menu {
        title: "한".to_owned(),
        lines: vec![
            MenuLine::Separator,
            MenuLine::Entry(MenuEntry {
                number: 7,
                title: "한".to_owned(),
                key: "c".to_owned(),
                modifiers: Modifiers(0x10_0000),
                is_checked: true,
                is_enabled: false,
            }),
        ],
    }]);
    let expected = [
        &[5, 1, 0],
        &HANGUL[..],
        &[2, 0, 0, 1],
        &SEVEN,
        &HANGUL,
        &[1, 0, 0, 0, 0x63, 0, 0, 0x10, 0, 1, 0],
    ]
    .concat();
    assert_eq!(kind_and_body(&order), expected);
}

fn element_of(kind: ElementKind) -> Element {
    Element {
        number: 7,
        list: Some(258),
        area: Area {
            x: 2.0,
            y: 0.5,
            width: 0.5,
            height: 2.0,
        },
        label: "한".to_owned(),
        has_a_menu: true,
        kind,
    }
}

#[test]
fn each_kind_of_element_is_written() {
    let terminal = TextOfATerminal {
        cell: Size {
            width: 0.5,
            height: 2.0,
        },
        is_focused: true,
        start: CellPlace { row: 1, column: 2 },
        end: CellPlace { row: 3, column: 4 },
        rows: vec![clusters(&[(1, 2, "한")]), clusters(&[])],
    };
    let of_the_terminal = [
        &[5],
        &HALF[..],
        &TWO,
        &[1, 1, 0, 2, 0, 3, 0, 4, 0, 2, 0, 1, 0, 1, 0, 2, 3, 0],
        &[0xED, 0x95, 0x9C, 0, 0],
    ]
    .concat();
    let kinds: [(ElementKind, &[u8]); 5] = [
        (ElementKind::List, &[1]),
        (ElementKind::EntryOfAList { is_selected: true }, &[2, 1]),
        (ElementKind::Button, &[3]),
        (ElementKind::Text, &[4]),
        (ElementKind::Terminal(terminal), &of_the_terminal),
    ];
    for (kind, bytes) in kinds {
        let expected = [
            &[6, 1, 0],
            &SEVEN[..],
            &[2, 1, 0, 0],
            &TWO,
            &HALF,
            &HALF,
            &TWO,
            &HANGUL,
            &[1],
            bytes,
        ]
        .concat();
        assert_eq!(
            kind_and_body(&Order::ShowElements(vec![element_of(kind)])),
            expected
        );
    }
}

#[test]
fn an_element_outside_a_list_names_the_list_0() {
    let element = Element {
        list: None,
        ..element_of(ElementKind::Text)
    };
    let bytes = kind_and_body(&Order::ShowElements(vec![element]));
    assert_eq!(bytes[7..11], [0, 0, 0, 0]);
}

#[test]
fn the_options_of_the_quick_terminal_are_written_with_a_number_for_the_edge() {
    for (edge, number) in [
        (Edge::Top, 1),
        (Edge::Bottom, 2),
        (Edge::Left, 3),
        (Edge::Right, 4),
    ] {
        for hides_without_the_keyboard in [true, false] {
            let order = Order::UseTheQuickTerminalOptions(QuickTerminalOptions {
                place: PlaceAtAnEdge { edge, percent: 2.0 },
                hides_without_the_keyboard,
            });
            let hides = [u8::from(hides_without_the_keyboard)];
            let expected = [&[27, number][..], &TWO, &hides];
            assert_eq!(kind_and_body(&order), expected.concat());
        }
    }
}

fn hangul() -> String {
    "한".to_owned()
}

#[test]
fn a_menu_and_a_panel_to_choose_from_are_written() {
    let orders: [(Order, &[&[u8]]); 3] = [
        (
            Order::OpenAMenu {
                number: 7,
                point: Point { x: 0.5, y: 2.0 },
                lines: vec![
                    LineToChoose::Title(hangul()),
                    LineToChoose::Item(hangul()),
                    LineToChoose::Separator,
                ],
            },
            &[
                &[14],
                &SEVEN,
                &HALF,
                &TWO,
                &[3, 0, 3],
                &HANGUL,
                &[2],
                &HANGUL,
                &[1],
            ],
        ),
        (
            Order::OpenTheFolderPanel(FolderPanel {
                number: 7,
                text: hangul(),
                button: "c".to_owned(),
                begins_at: "/".to_owned(),
            }),
            &[
                &[15],
                &SEVEN,
                &HANGUL,
                &[1, 0, 0, 0, 0x63, 1, 0, 0, 0, 0x2F],
            ],
        ),
        (Order::CloseWhatIsOpen { number: 7 }, &[&[16], &SEVEN]),
    ];
    for (order, bytes) in orders {
        assert_eq!(kind_and_body(&order), bytes.concat());
    }
}

#[test]
fn the_other_orders_are_written() {
    let opening = |fills_its_screen| Order::OpenTheWindow(OpeningOfTheWindow { fills_its_screen });
    let orders: [(Order, &[&[u8]]); 27] = [
        (Order::ShowTheMouseAs(ShapeOfTheMouse::Arrow), &[&[28, 1]]),
        (Order::ShowTheMouseAs(ShapeOfTheMouse::Hand), &[&[28, 2]]),
        (Order::ShowTheMouseAs(ShapeOfTheMouse::Text), &[&[28, 3]]),
        (Order::EndTheComposition, &[&[4]]),
        (Order::Announce(hangul()), &[&[7], &HANGUL]),
        (
            Order::WriteTheClipboard {
                number: 7,
                text: hangul(),
            },
            &[&[8], &SEVEN, &HANGUL],
        ),
        (
            Order::ReadTheClipboard {
                question: 7,
                most_bytes: 258,
            },
            &[&[9], &SEVEN, &[2, 1, 0, 0]],
        ),
        (
            Order::Open {
                number: 7,
                address: hangul(),
            },
            &[&[10], &SEVEN, &HANGUL],
        ),
        (Order::ShowInTheFinder(hangul()), &[&[11], &HANGUL]),
        (Order::Act(Act::ShowTheWindow), &[&[12, 1]]),
        (Order::Act(Act::CloseTheWindow), &[&[12, 2]]),
        (Order::Act(Act::MinimiseTheWindow), &[&[12, 3]]),
        (Order::Act(Act::ListTheEmoji), &[&[12, 4]]),
        (Order::Act(Act::ShowOrHideTheQuickTerminal), &[&[12, 5]]),
        (Order::Act(Act::BringQuestionsToTheFront), &[&[12, 6]]),
        (Order::Act(Act::LeaveQuestionsWhereTheyAre), &[&[12, 7]]),
        (Order::End, &[&[13]]),
        (Order::AskWhatMacosAllows, &[&[17]]),
        (Order::AskForThePermission, &[&[18]]),
        (
            Order::GiveTheNotification(Notification {
                number: 7,
                title: hangul(),
                subtitle: "c".to_owned(),
                text: "/".to_owned(),
            }),
            &[
                &[19],
                &SEVEN,
                &HANGUL,
                &[1, 0, 0, 0, 0x63, 1, 0, 0, 0, 0x2F],
            ],
        ),
        (
            Order::TakeAwayTheNotification { number: 7 },
            &[&[20], &SEVEN],
        ),
        (Order::MarkTheIcon(7), &[&[21], &SEVEN]),
        (opening(false), &[&[24, 0]]),
        (opening(true), &[&[24, 1]]),
        (
            Order::TellTheOtherWindow(ConfigurationOfAWindow::ReadsTheFilesAgain),
            &[&[25, 1]],
        ),
        (
            Order::TellTheOtherWindow(ConfigurationOfAWindow::IsTheDefault),
            &[&[25, 2]],
        ),
        (
            Order::TellTheOtherWindow(ConfigurationOfAWindow::IsThatOfTheFiles),
            &[&[25, 3]],
        ),
    ];
    for (order, bytes) in orders {
        assert_eq!(kind_and_body(&order), bytes.concat());
    }
}

#[test]
fn a_list_and_a_message_have_a_limit() {
    let families = |count| {
        Order::UseFonts(FontOrder {
            number: 1,
            size: 14.0,
            families: vec![String::new(); count],
        })
    };
    assert!(families(65_535).message().is_ok());
    assert_eq!(
        families(65_536).message(),
        Err(NotWritten::TooManyEntries(65_536))
    );
    let announcement = |length: usize| Order::Announce("a".repeat(length)).message();
    assert!(announcement(16_777_216 - 5).is_ok());
    assert_eq!(
        announcement(16_777_216 - 4),
        Err(NotWritten::MessageTooLong(16_777_217))
    );
}
