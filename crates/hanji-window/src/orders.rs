mod elements;
mod pictures;

use std::fmt;

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::fault::Fault;
use hanji_configuration::pipe::fields::{
    byte, flag, length, number_of_2_bytes, number_of_4_bytes, point, text, texts,
};
use hanji_configuration::pipe::order::{
    Act, BoundKey, BoundTo, FolderPanel, FontOrder, KeyFromEveryApp, KeyRules, LineToChoose, Menu,
    MenuEntry, MenuLine, Notification, OpeningOfTheWindow, Order, ShapeOfTheMouse,
};
use hanji_configuration::pipe::told::Modifiers;
use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge, QuickTerminalOptions};

use elements::element;
use pictures::picture;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Misread {
    Field(Fault),
    Clips,
}

impl From<Fault> for Misread {
    fn from(fault: Fault) -> Self {
        Self::Field(fault)
    }
}

impl fmt::Display for Misread {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Field(fault) => write!(formatter, "{fault}"),
            Self::Clips => formatter.write_str("the clips of a picture do not end as they begin"),
        }
    }
}

pub fn order_in(message: &[u8]) -> Result<Order, Misread> {
    let rest = &mut &*message;
    let order = match byte(rest)? {
        1 => Order::Draw {
            number: number_of_4_bytes(rest)?,
            picture: picture(rest)?,
        },
        2 => Order::UseFonts(FontOrder {
            number: number_of_4_bytes(rest)?,
            size: length(rest)?,
            families: texts(rest)?,
        }),
        3 => Order::UseKeyRules(KeyRules {
            every_key_goes_to_the_app: flag(rest)?,
            option_is_alt: flag(rest)?,
            bound: list(rest, bound_key)?,
        }),
        4 => Order::EndTheComposition,
        5 => Order::ShowMenus(list(rest, menu)?),
        6 => Order::ShowElements(list(rest, element)?),
        7 => Order::Announce(text(rest)?),
        8 => Order::WriteTheClipboard {
            number: number_of_4_bytes(rest)?,
            text: text(rest)?,
        },
        9 => Order::ReadTheClipboard {
            question: number_of_4_bytes(rest)?,
            most_bytes: number_of_4_bytes(rest)?,
        },
        10 => Order::Open {
            number: number_of_4_bytes(rest)?,
            address: text(rest)?,
        },
        11 => Order::ShowInTheFinder(text(rest)?),
        12 => Order::Act(act(rest)?),
        13 => Order::End,
        14 => Order::OpenAMenu {
            number: number_of_4_bytes(rest)?,
            point: point(rest)?,
            lines: list(rest, line_to_choose)?,
        },
        15 => Order::OpenTheFolderPanel(FolderPanel {
            number: number_of_4_bytes(rest)?,
            text: text(rest)?,
            button: text(rest)?,
            begins_at: text(rest)?,
        }),
        16 => Order::CloseWhatIsOpen {
            number: number_of_4_bytes(rest)?,
        },
        17 => Order::AskWhatMacosAllows,
        18 => Order::AskForThePermission,
        19 => Order::GiveTheNotification(Notification {
            number: number_of_4_bytes(rest)?,
            title: text(rest)?,
            subtitle: text(rest)?,
            text: text(rest)?,
        }),
        20 => Order::TakeAwayTheNotification {
            number: number_of_4_bytes(rest)?,
        },
        21 => Order::MarkTheIcon(number_of_4_bytes(rest)?),
        22 => Order::AskForTheFontsOfOneWidth,
        23 => Order::OpenAsPlainText(text(rest)?),
        24 => Order::OpenTheWindow(OpeningOfTheWindow {
            fills_its_screen: flag(rest)?,
        }),
        25 => Order::TellTheOtherWindow(ConfigurationOfAWindow::numbered(byte(rest)?)?),
        26 => Order::TakeTheKeysFromEveryApp(list(rest, key_from_every_app)?),
        27 => Order::UseTheQuickTerminalOptions(QuickTerminalOptions {
            place: PlaceAtAnEdge {
                edge: Edge::numbered(byte(rest)?)?,
                percent: length(rest)?,
            },
            hides_without_the_keyboard: flag(rest)?,
        }),
        28 => Order::ShowTheMouseAs(shape_of_the_mouse(rest)?),
        other => return Err(Fault::UnknownKind(other).into()),
    };
    if rest.is_empty() {
        Ok(order)
    } else {
        Err(Fault::GoesOn(rest.len()).into())
    }
}

fn list<Entry>(
    rest: &mut &[u8],
    read: impl Fn(&mut &[u8]) -> Result<Entry, Fault>,
) -> Result<Vec<Entry>, Fault> {
    let count = number_of_2_bytes(rest)?;
    (0..count).map(|_| read(rest)).collect()
}

fn bound_key(rest: &mut &[u8]) -> Result<BoundKey, Fault> {
    Ok(BoundKey {
        is_with_shift: flag(rest)?,
        is_with_option: flag(rest)?,
        key: bound_to(rest)?,
    })
}

fn key_from_every_app(rest: &mut &[u8]) -> Result<KeyFromEveryApp, Fault> {
    Ok(KeyFromEveryApp {
        written: text(rest)?,
        modifiers: Modifiers(number_of_4_bytes(rest)?),
        key: bound_to(rest)?,
    })
}

fn bound_to(rest: &mut &[u8]) -> Result<BoundTo, Fault> {
    if flag(rest)? {
        text(rest).map(BoundTo::Sign)
    } else {
        number_of_2_bytes(rest).map(BoundTo::Code)
    }
}

fn menu(rest: &mut &[u8]) -> Result<Menu, Fault> {
    Ok(Menu {
        title: text(rest)?,
        lines: list(rest, menu_line)?,
    })
}

fn menu_line(rest: &mut &[u8]) -> Result<MenuLine, Fault> {
    if !flag(rest)? {
        return Ok(MenuLine::Separator);
    }
    Ok(MenuLine::Entry(MenuEntry {
        number: number_of_4_bytes(rest)?,
        title: text(rest)?,
        key: text(rest)?,
        modifiers: Modifiers(number_of_4_bytes(rest)?),
        is_checked: flag(rest)?,
        is_enabled: flag(rest)?,
    }))
}

fn act(rest: &mut &[u8]) -> Result<Act, Fault> {
    match byte(rest)? {
        1 => Ok(Act::ShowTheWindow),
        2 => Ok(Act::CloseTheWindow),
        3 => Ok(Act::MinimiseTheWindow),
        4 => Ok(Act::ListTheEmoji),
        5 => Ok(Act::ShowOrHideTheQuickTerminal),
        6 => Ok(Act::BringQuestionsToTheFront),
        7 => Ok(Act::LeaveQuestionsWhereTheyAre),
        other => Err(Fault::NotAValue(other)),
    }
}

fn shape_of_the_mouse(rest: &mut &[u8]) -> Result<ShapeOfTheMouse, Fault> {
    match byte(rest)? {
        1 => Ok(ShapeOfTheMouse::Arrow),
        2 => Ok(ShapeOfTheMouse::Hand),
        3 => Ok(ShapeOfTheMouse::Text),
        other => Err(Fault::NotAValue(other)),
    }
}

fn line_to_choose(rest: &mut &[u8]) -> Result<LineToChoose, Fault> {
    match byte(rest)? {
        1 => Ok(LineToChoose::Separator),
        2 => text(rest).map(LineToChoose::Item),
        3 => text(rest).map(LineToChoose::Title),
        other => Err(Fault::NotAValue(other)),
    }
}
