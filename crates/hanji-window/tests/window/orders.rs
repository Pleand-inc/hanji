#![cfg(test)]

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::elements::{CellPlace, Element, ElementKind, TextOfATerminal};
use hanji_configuration::pipe::fault::Fault;
use hanji_configuration::pipe::frame::{Incoming, framed};
use hanji_configuration::pipe::order::{
    Act, BoundKey, BoundTo, FolderPanel, FontOrder, KeyFromEveryApp, KeyRules, LineToChoose, Menu,
    MenuEntry, MenuLine, Notification, OpeningOfTheWindow, Order, ShapeOfTheMouse,
};
use hanji_configuration::pipe::picture::{
    Clusters, CursorForm, Field, Item, LineKind, Picture, TextAlign, TextLook,
};
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::Modifiers;
use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge, QuickTerminalOptions};
use hanji_window::orders::{Misread, order_in};

const AREA: Area = Area {
    x: 1.0,
    y: 2.5,
    width: 30.0,
    height: 4.0,
};
const POINT: Point = Point { x: 8.0, y: 16.0 };
const SIZE: Size = Size {
    width: 800.0,
    height: 600.0,
};
const COLOR: Color = Color {
    red: 1,
    green: 2,
    blue: 3,
    alpha: 4,
};
const LOOK: TextLook = TextLook {
    is_in_the_font_of_the_terminal: true,
    is_bold: false,
    size: 13.0,
};
const KIND_OF_A_PICTURE: u8 = 1;
const KIND_OF_AN_ACT: u8 = 12;
const KIND_OF_THE_END: u8 = 13;
const KIND_OF_THE_QUICK_TERMINAL_OPTIONS: u8 = 27;
const KIND_OF_THE_SHAPE_OF_THE_MOUSE: u8 = 28;
const ITEMS_OF_AN_UNKNOWN_KIND: [u8; 2] = [0, 12];
const KIND_OF_A_LABEL: u8 = 5;
const KIND_OF_AN_OPENING_MENU: u8 = 14;
const BYTES_BEFORE_THE_LINES_OF_A_MENU: usize = 12;
const BYTES_OF_AN_AREA: usize = 16;
const BYTES_OF_A_LOOK: usize = 6;

fn read(message: &[u8]) -> Result<Order, Misread> {
    let mut incoming = Incoming::default();
    incoming.add(message);
    order_in(&incoming.message().unwrap().unwrap())
}

fn comes_back_whole(order: &Order) {
    assert_eq!(read(&order.message().unwrap()).as_ref(), Ok(order));
}

fn clusters() -> Clusters {
    let mut clusters = Clusters::default();
    clusters.push((0, 1), "a");
    clusters.push((3, 2), "한");
    clusters
}

fn drawn(items: Vec<Item>) -> Order {
    Order::Draw {
        number: 70_000,
        picture: Picture {
            size: SIZE,
            base: COLOR,
            items,
        },
    }
}

fn message_of_a_picture_with_one_item(item: &[u8]) -> Vec<u8> {
    let Order::Draw { .. } = drawn(Vec::new()) else {
        panic!("the order is a picture");
    };
    let without_items = drawn(Vec::new()).message().unwrap();
    let body_without_the_count = &without_items[5..without_items.len() - 4];
    let body = [body_without_the_count, &1_u32.to_le_bytes(), item].concat();
    framed(KIND_OF_A_PICTURE, &body).unwrap()
}

#[test]
fn every_item_of_a_picture_is_read() {
    let line = |kind| Item::Line {
        point: POINT,
        cells: 300,
        kind,
        color: COLOR,
    };
    let cursor = |form| Item::Cursor {
        point: POINT,
        cells: 2,
        form,
        color: COLOR,
    };
    let label = |align| Item::Label {
        area: AREA,
        look: LOOK,
        align,
        color: COLOR,
        text: "탭".to_owned(),
    };
    comes_back_whole(&drawn(vec![
        Item::Clip(AREA),
        Item::Fill {
            area: AREA,
            radius: 3.0,
            color: COLOR,
        },
        Item::Outline {
            area: AREA,
            radius: 3.0,
            color: COLOR,
            thickness: 1.5,
        },
        Item::Cells {
            point: POINT,
            is_bold: true,
            is_italic: false,
            color: COLOR,
            clusters: clusters(),
        },
        line(LineKind::Straight),
        line(LineKind::Double),
        line(LineKind::Curly),
        line(LineKind::Dotted),
        line(LineKind::Dashed),
        line(LineKind::ThroughTheLetters),
        line(LineKind::AboveTheLetters),
        Item::EndOfTheClip,
        label(TextAlign::Start),
        label(TextAlign::Center),
        label(TextAlign::End),
        Item::Field(Field {
            area: AREA,
            look: LOOK,
            color: COLOR,
            color_of_the_cursor: COLOR,
            color_of_the_selection: COLOR,
            has_the_cursor_before_the_selection: true,
            before: "a".to_owned(),
            selected: "b".to_owned(),
            composition: "한".to_owned(),
            after: "c".to_owned(),
        }),
        Item::TurningSign {
            area: AREA,
            step: 7,
            color: COLOR,
        },
        cursor(CursorForm::Block),
        cursor(CursorForm::Bar),
        cursor(CursorForm::Underline),
        cursor(CursorForm::Outline),
        Item::PlaceOfTheInput(AREA),
    ]));
}

#[test]
fn the_fonts_and_the_rules_of_the_keys_are_read() {
    comes_back_whole(&Order::UseFonts(FontOrder {
        number: 3,
        size: 14.0,
        families: vec!["Cascadia Mono".to_owned(), "맑은 고딕".to_owned()],
    }));
    comes_back_whole(&Order::UseKeyRules(KeyRules {
        every_key_goes_to_the_app: true,
        option_is_alt: false,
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
    }));
}

#[test]
fn the_menus_and_what_is_chosen_from_are_read() {
    comes_back_whole(&Order::ShowMenus(vec![Menu {
        title: "편집".to_owned(),
        lines: vec![
            MenuLine::Entry(MenuEntry {
                number: 9,
                title: "복사".to_owned(),
                key: "c".to_owned(),
                modifiers: Modifiers(0x10_0000),
                is_checked: false,
                is_enabled: true,
            }),
            MenuLine::Separator,
        ],
    }]));
    comes_back_whole(&Order::OpenAMenu {
        number: 5,
        point: POINT,
        lines: vec![
            LineToChoose::Separator,
            LineToChoose::Title("탭".to_owned()),
            LineToChoose::Item("닫기".to_owned()),
        ],
    });
    comes_back_whole(&Order::OpenTheFolderPanel(FolderPanel {
        number: 6,
        text: "a".to_owned(),
        button: "b".to_owned(),
        begins_at: "/Users/person".to_owned(),
    }));
    comes_back_whole(&Order::CloseWhatIsOpen { number: 6 });
}

#[test]
fn every_kind_of_element_is_read() {
    let element = |list, kind| Element {
        number: 1,
        list,
        area: AREA,
        label: "이름".to_owned(),
        has_a_menu: true,
        kind,
    };
    comes_back_whole(&Order::ShowElements(vec![
        element(None, ElementKind::List),
        element(Some(1), ElementKind::EntryOfAList { is_selected: true }),
        element(None, ElementKind::Button),
        element(None, ElementKind::Text),
        element(
            None,
            ElementKind::Terminal(TextOfATerminal {
                cell: SIZE,
                is_focused: true,
                start: CellPlace { row: 1, column: 2 },
                end: CellPlace { row: 3, column: 4 },
                rows: vec![clusters(), Clusters::default()],
            }),
        ),
    ]));
}

#[test]
fn every_other_order_is_read() {
    let text = || "한".to_owned();
    let orders = [
        Order::EndTheComposition,
        Order::Announce(text()),
        Order::WriteTheClipboard {
            number: 1,
            text: text(),
        },
        Order::ReadTheClipboard {
            question: 2,
            most_bytes: 3,
        },
        Order::Open {
            number: 4,
            address: text(),
        },
        Order::ShowInTheFinder(text()),
        Order::Act(Act::ShowTheWindow),
        Order::Act(Act::CloseTheWindow),
        Order::Act(Act::MinimiseTheWindow),
        Order::Act(Act::ListTheEmoji),
        Order::Act(Act::ShowOrHideTheQuickTerminal),
        Order::Act(Act::BringQuestionsToTheFront),
        Order::Act(Act::LeaveQuestionsWhereTheyAre),
        Order::End,
        Order::AskWhatMacosAllows,
        Order::AskForThePermission,
        Order::GiveTheNotification(Notification {
            number: 5,
            title: text(),
            subtitle: String::new(),
            text: text(),
        }),
        Order::TakeAwayTheNotification { number: 6 },
        Order::MarkTheIcon(7),
        Order::AskForTheFontsOfOneWidth,
        Order::OpenAsPlainText(text()),
        Order::OpenTheWindow(OpeningOfTheWindow {
            fills_its_screen: true,
        }),
        Order::OpenTheWindow(OpeningOfTheWindow {
            fills_its_screen: false,
        }),
        Order::TellTheOtherWindow(ConfigurationOfAWindow::ReadsTheFilesAgain),
        Order::TellTheOtherWindow(ConfigurationOfAWindow::IsTheDefault),
        Order::TellTheOtherWindow(ConfigurationOfAWindow::IsThatOfTheFiles),
        Order::TakeTheKeysFromEveryApp(vec![
            KeyFromEveryApp {
                written: text(),
                modifiers: Modifiers(0x10_0000),
                key: BoundTo::Code(258),
            },
            KeyFromEveryApp {
                written: String::new(),
                modifiers: Modifiers(0),
                key: BoundTo::Sign(text()),
            },
        ]),
    ];
    orders.iter().for_each(comes_back_whole);
}

#[test]
fn the_options_of_the_quick_terminal_are_read_for_each_edge() {
    for edge in Edge::ALL {
        for hides_without_the_keyboard in [true, false] {
            comes_back_whole(&Order::UseTheQuickTerminalOptions(QuickTerminalOptions {
                place: PlaceAtAnEdge {
                    edge,
                    percent: 33.5,
                },
                hides_without_the_keyboard,
            }));
        }
    }
}

#[test]
fn each_shape_of_the_mouse_is_read() {
    for shape in [
        ShapeOfTheMouse::Arrow,
        ShapeOfTheMouse::Hand,
        ShapeOfTheMouse::Text,
    ] {
        comes_back_whole(&Order::ShowTheMouseAs(shape));
    }
}

#[test]
fn a_message_that_is_not_whole_is_refused() {
    let act_without_its_number = framed(KIND_OF_AN_ACT, &[]).unwrap();
    assert_eq!(
        read(&act_without_its_number),
        Err(Misread::Field(Fault::EndsEarly))
    );
    let end_with_a_byte_more = framed(KIND_OF_THE_END, &[0]).unwrap();
    assert_eq!(
        read(&end_with_a_byte_more),
        Err(Misread::Field(Fault::GoesOn(1)))
    );
}

#[test]
fn a_kind_without_a_meaning_is_refused() {
    for kind in [0, 29] {
        assert_eq!(
            read(&framed(kind, &[]).unwrap()),
            Err(Misread::Field(Fault::UnknownKind(kind)))
        );
    }
    for kind in ITEMS_OF_AN_UNKNOWN_KIND {
        assert_eq!(
            read(&message_of_a_picture_with_one_item(&[kind])),
            Err(Misread::Field(Fault::UnknownKind(kind)))
        );
    }
    assert_eq!(
        read(&framed(KIND_OF_AN_ACT, &[8]).unwrap()),
        Err(Misread::Field(Fault::NotAValue(8)))
    );
    for edge in [0, 5] {
        let options = framed(KIND_OF_THE_QUICK_TERMINAL_OPTIONS, &[edge, 0, 0, 0, 0, 1]);
        assert_eq!(
            read(&options.unwrap()),
            Err(Misread::Field(Fault::NotAValue(edge)))
        );
    }
}

#[test]
fn a_shape_of_the_mouse_without_a_meaning_is_refused() {
    for number in [0, 4] {
        let shape = framed(KIND_OF_THE_SHAPE_OF_THE_MOUSE, &[number]).unwrap();
        assert_eq!(read(&shape), Err(Misread::Field(Fault::NotAValue(number))));
    }
}

#[test]
fn a_line_of_a_menu_of_an_unknown_kind_is_refused() {
    for kind in [0, 4] {
        let menu = [&[0; BYTES_BEFORE_THE_LINES_OF_A_MENU][..], &[1, 0], &[kind]].concat();
        assert_eq!(
            read(&framed(KIND_OF_AN_OPENING_MENU, &menu).unwrap()),
            Err(Misread::Field(Fault::NotAValue(kind)))
        );
    }
}

#[test]
fn a_label_whose_words_stand_nowhere_is_refused() {
    for number in [0, 4] {
        let label = [
            &[KIND_OF_A_LABEL][..],
            &[0; BYTES_OF_AN_AREA],
            &[0; BYTES_OF_A_LOOK],
            &[number],
        ]
        .concat();
        assert_eq!(
            read(&message_of_a_picture_with_one_item(&label)),
            Err(Misread::Field(Fault::NotAValue(number)))
        );
    }
}

#[test]
fn a_picture_whose_clips_do_not_end_as_they_begin_is_refused() {
    let unbalanced = [
        vec![Item::Clip(AREA)],
        vec![Item::EndOfTheClip],
        vec![Item::EndOfTheClip, Item::Clip(AREA)],
    ];
    for items in unbalanced {
        let message = drawn(items).message().unwrap();
        assert_eq!(read(&message), Err(Misread::Clips));
    }
}
