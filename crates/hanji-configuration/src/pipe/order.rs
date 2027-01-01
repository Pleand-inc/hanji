use crate::pipe::configuration::ConfigurationOfAWindow;
use crate::pipe::elements::Element;
use crate::pipe::fault::NotWritten;
use crate::pipe::picture::Picture;
use crate::pipe::shape::Point;
use crate::pipe::told::Modifiers;
use crate::pipe::writer::Writer;
use crate::quick_terminal::QuickTerminalOptions;

#[derive(Clone, PartialEq, Debug)]
pub struct FontOrder {
    pub number: u32,
    pub size: f32,
    pub families: Vec<String>,
}

impl FontOrder {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.number_of_4_bytes(self.number);
        writer.length(self.size);
        writer.list(&self.families, |writer, family| writer.text(family))
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BoundTo {
    Code(u16),
    Sign(String),
}

impl BoundTo {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        match self {
            Self::Code(code) => {
                writer.flag(false);
                writer.number_of_2_bytes(*code);
                Ok(())
            }
            Self::Sign(sign) => {
                writer.flag(true);
                writer.text(sign)
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BoundKey {
    pub is_with_shift: bool,
    pub is_with_option: bool,
    pub key: BoundTo,
}

impl BoundKey {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.flag(self.is_with_shift);
        writer.flag(self.is_with_option);
        self.key.write(writer)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeyFromEveryApp {
    pub written: String,
    pub modifiers: Modifiers,
    pub key: BoundTo,
}

impl KeyFromEveryApp {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.text(&self.written)?;
        writer.number_of_4_bytes(self.modifiers.0);
        self.key.write(writer)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeyRules {
    pub every_key_goes_to_the_app: bool,
    pub option_is_alt: bool,
    pub bound: Vec<BoundKey>,
}

impl KeyRules {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.flag(self.every_key_goes_to_the_app);
        writer.flag(self.option_is_alt);
        writer.list(&self.bound, |writer, key| key.write(writer))
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MenuEntry {
    pub number: u32,
    pub title: String,
    pub key: String,
    pub modifiers: Modifiers,
    pub is_checked: bool,
    pub is_enabled: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MenuLine {
    Separator,
    Entry(MenuEntry),
}

impl MenuLine {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        match self {
            Self::Separator => writer.flag(false),
            Self::Entry(entry) => {
                writer.flag(true);
                writer.number_of_4_bytes(entry.number);
                writer.text(&entry.title)?;
                writer.text(&entry.key)?;
                writer.number_of_4_bytes(entry.modifiers.0);
                writer.flag(entry.is_checked);
                writer.flag(entry.is_enabled);
            }
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Menu {
    pub title: String,
    pub lines: Vec<MenuLine>,
}

impl Menu {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.text(&self.title)?;
        writer.list(&self.lines, |writer, line| line.write(writer))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    ShowTheWindow,
    CloseTheWindow,
    MinimiseTheWindow,
    ListTheEmoji,
    ShowOrHideTheQuickTerminal,
    BringQuestionsToTheFront,
    LeaveQuestionsWhereTheyAre,
}

impl Act {
    fn number(self) -> u8 {
        match self {
            Self::ShowTheWindow => 1,
            Self::CloseTheWindow => 2,
            Self::MinimiseTheWindow => 3,
            Self::ListTheEmoji => 4,
            Self::ShowOrHideTheQuickTerminal => 5,
            Self::BringQuestionsToTheFront => 6,
            Self::LeaveQuestionsWhereTheyAre => 7,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ShapeOfTheMouse {
    #[default]
    Arrow,
    Hand,
    Text,
}

impl ShapeOfTheMouse {
    fn number(self) -> u8 {
        match self {
            Self::Arrow => 1,
            Self::Hand => 2,
            Self::Text => 3,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LineToChoose {
    Separator,
    Item(String),
    Title(String),
}

impl LineToChoose {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        let (number, text) = match self {
            Self::Separator => {
                writer.byte(1);
                return Ok(());
            }
            Self::Item(text) => (2, text),
            Self::Title(text) => (3, text),
        };
        writer.byte(number);
        writer.text(text)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FolderPanel {
    pub number: u32,
    pub text: String,
    pub button: String,
    pub begins_at: String,
}

impl FolderPanel {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.number_of_4_bytes(self.number);
        writer.text(&self.text)?;
        writer.text(&self.button)?;
        writer.text(&self.begins_at)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Notification {
    pub number: u32,
    pub title: String,
    pub subtitle: String,
    pub text: String,
}

impl Notification {
    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.number_of_4_bytes(self.number);
        writer.text(&self.title)?;
        writer.text(&self.subtitle)?;
        writer.text(&self.text)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Order {
    Draw {
        number: u32,
        picture: Picture,
    },
    UseFonts(FontOrder),
    UseKeyRules(KeyRules),
    EndTheComposition,
    ShowMenus(Vec<Menu>),
    ShowElements(Vec<Element>),
    Announce(String),
    WriteTheClipboard {
        number: u32,
        text: String,
    },
    ReadTheClipboard {
        question: u32,
        most_bytes: u32,
    },
    Open {
        number: u32,
        address: String,
    },
    ShowInTheFinder(String),
    Act(Act),
    End,
    OpenAMenu {
        number: u32,
        point: Point,
        lines: Vec<LineToChoose>,
    },
    OpenTheFolderPanel(FolderPanel),
    CloseWhatIsOpen {
        number: u32,
    },
    AskWhatMacosAllows,
    AskForThePermission,
    GiveTheNotification(Notification),
    TakeAwayTheNotification {
        number: u32,
    },
    MarkTheIcon(u32),
    AskForTheFontsOfOneWidth,
    OpenAsPlainText(String),
    OpenTheWindow(OpeningOfTheWindow),
    TellTheOtherWindow(ConfigurationOfAWindow),
    TakeTheKeysFromEveryApp(Vec<KeyFromEveryApp>),
    UseTheQuickTerminalOptions(QuickTerminalOptions),
    ShowTheMouseAs(ShapeOfTheMouse),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OpeningOfTheWindow {
    pub fills_its_screen: bool,
}

impl QuickTerminalOptions {
    fn write(self, writer: &mut Writer) {
        writer.byte(self.place.edge.number());
        writer.length(self.place.percent);
        writer.flag(self.hides_without_the_keyboard);
    }
}

impl Order {
    fn kind(&self) -> u8 {
        match self {
            Self::Draw { .. } => 1,
            Self::UseFonts(_) => 2,
            Self::UseKeyRules(_) => 3,
            Self::EndTheComposition => 4,
            Self::ShowMenus(_) => 5,
            Self::ShowElements(_) => 6,
            Self::Announce(_) => 7,
            Self::WriteTheClipboard { .. } => 8,
            Self::ReadTheClipboard { .. } => 9,
            Self::Open { .. } => 10,
            Self::ShowInTheFinder(_) => 11,
            Self::Act(_) => 12,
            Self::End => 13,
            Self::OpenAMenu { .. } => 14,
            Self::OpenTheFolderPanel(_) => 15,
            Self::CloseWhatIsOpen { .. } => 16,
            Self::AskWhatMacosAllows => 17,
            Self::AskForThePermission => 18,
            Self::GiveTheNotification(_) => 19,
            Self::TakeAwayTheNotification { .. } => 20,
            Self::MarkTheIcon(_) => 21,
            Self::AskForTheFontsOfOneWidth => 22,
            Self::OpenAsPlainText(_) => 23,
            Self::OpenTheWindow(_) => 24,
            Self::TellTheOtherWindow(_) => 25,
            Self::TakeTheKeysFromEveryApp(_) => 26,
            Self::UseTheQuickTerminalOptions(_) => 27,
            Self::ShowTheMouseAs(_) => 28,
        }
    }

    pub fn message(&self) -> Result<Vec<u8>, NotWritten> {
        let mut writer = Writer::default();
        self.write(&mut writer)?;
        writer.message(self.kind())
    }

    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        match self {
            Self::Draw { number, picture } => {
                writer.number_of_4_bytes(*number);
                picture.write(writer)
            }
            Self::UseFonts(fonts) => fonts.write(writer),
            Self::UseKeyRules(rules) => rules.write(writer),
            Self::ShowMenus(menus) => writer.list(menus, |writer, menu| menu.write(writer)),
            Self::ShowElements(elements) => {
                writer.list(elements, |writer, element| element.write(writer))
            }
            Self::Announce(text) | Self::ShowInTheFinder(text) | Self::OpenAsPlainText(text) => {
                writer.text(text)
            }
            Self::WriteTheClipboard { number, text }
            | Self::Open {
                number,
                address: text,
            } => {
                writer.number_of_4_bytes(*number);
                writer.text(text)
            }
            Self::ReadTheClipboard {
                question,
                most_bytes,
            } => {
                writer.number_of_4_bytes(*question);
                writer.number_of_4_bytes(*most_bytes);
                Ok(())
            }
            Self::Act(act) => {
                writer.byte(act.number());
                Ok(())
            }
            Self::OpenAMenu {
                number,
                point,
                lines,
            } => {
                writer.number_of_4_bytes(*number);
                writer.point(*point);
                writer.list(lines, |writer, line| line.write(writer))
            }
            Self::OpenTheFolderPanel(panel) => panel.write(writer),
            Self::GiveTheNotification(notification) => notification.write(writer),
            Self::OpenTheWindow(opening) => {
                writer.flag(opening.fills_its_screen);
                Ok(())
            }
            Self::TellTheOtherWindow(configuration) => {
                writer.byte(configuration.number());
                Ok(())
            }
            Self::TakeTheKeysFromEveryApp(keys) => {
                writer.list(keys, |writer, key| key.write(writer))
            }
            Self::UseTheQuickTerminalOptions(options) => {
                options.write(writer);
                Ok(())
            }
            Self::ShowTheMouseAs(shape) => {
                writer.byte(shape.number());
                Ok(())
            }
            Self::CloseWhatIsOpen { number }
            | Self::TakeAwayTheNotification { number }
            | Self::MarkTheIcon(number) => {
                writer.number_of_4_bytes(*number);
                Ok(())
            }
            Self::EndTheComposition
            | Self::End
            | Self::AskWhatMacosAllows
            | Self::AskForThePermission
            | Self::AskForTheFontsOfOneWidth => Ok(()),
        }
    }
}
