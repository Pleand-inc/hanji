use hanji_configuration::keys::{Combination, KEY_OF_THE_APP};
use hanji_configuration::layers::Layers;
use hanji_configuration::pipe::order::{Menu, MenuEntry, MenuLine};
use hanji_configuration::pipe::told::{Key, Modifiers};
use hanji_configuration::shown_keys::{KEY_OF_THE_ITEM_FOR_THE_SETTINGS, ShownKey};

const NAME_OF_THE_APP: &str = "hanji";
pub const NAME_OF_THE_COMMAND_FOR_THE_PALETTE: &str = "open-command-palette";
const NAME_OF_THE_MENU_FOR_TABS: &str = "탭";
const NAME_OF_THE_MENU_FOR_EDITING: &str = "편집";
const NAME_OF_THE_MENU_FOR_THE_VIEW: &str = "보기";
const NAME_OF_THE_MENU_FOR_THE_WINDOW: &str = "윈도우";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommandForTabs {
    OpenOne,
    OpenOneInAnotherFolder,
    ShowTheOneBefore,
    ShowTheOneAfter,
    ShowTheNextToCheck,
    OpenOrCloseTheDrawer,
    Rename,
    Close,
}

const ALL_FOR_TABS: [CommandForTabs; 8] = [
    CommandForTabs::OpenOne,
    CommandForTabs::OpenOneInAnotherFolder,
    CommandForTabs::ShowTheOneBefore,
    CommandForTabs::ShowTheOneAfter,
    CommandForTabs::ShowTheNextToCheck,
    CommandForTabs::OpenOrCloseTheDrawer,
    CommandForTabs::Rename,
    CommandForTabs::Close,
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum WhatIsThere {
    NothingForAKey,
    AWindowOutOfSight,
    AWindowWithoutATab,
    AShownTab,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TabsForTheMenu {
    pub there_is: WhatIsThere,
    pub is_the_drawer_open: bool,
}

impl CommandForTabs {
    fn number(self) -> u32 {
        match self {
            Self::OpenOne => 16,
            Self::OpenOneInAnotherFolder => 17,
            Self::ShowTheOneBefore => 18,
            Self::ShowTheOneAfter => 19,
            Self::ShowTheNextToCheck => 20,
            Self::OpenOrCloseTheDrawer => 21,
            Self::Rename => 22,
            Self::Close => 23,
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::OpenOne => "new-tab",
            Self::OpenOneInAnotherFolder => "open-folders",
            Self::ShowTheOneBefore => "select-tab-before",
            Self::ShowTheOneAfter => "select-tab-after",
            Self::ShowTheNextToCheck => "select-tab-to-check",
            Self::OpenOrCloseTheDrawer => "toggle-drawer",
            Self::Rename => "rename-tab",
            Self::Close => "close-tab",
        }
    }

    fn title(self, tabs: TabsForTheMenu) -> &'static str {
        match self {
            Self::OpenOne => "새 탭",
            Self::OpenOneInAnotherFolder => "다른 폴더에서 새 탭…",
            Self::ShowTheOneBefore => "이전 탭",
            Self::ShowTheOneAfter => "다음 탭",
            Self::ShowTheNextToCheck => "확인할 다음 탭",
            Self::OpenOrCloseTheDrawer if tabs.is_the_drawer_open => "서랍 닫기",
            Self::OpenOrCloseTheDrawer => "서랍 열기",
            Self::Rename => "이름 바꾸기",
            Self::Close => "닫기",
        }
    }

    fn needs(self) -> WhatIsThere {
        match self {
            Self::OpenOne | Self::OpenOneInAnotherFolder => WhatIsThere::AWindowOutOfSight,
            Self::Close => WhatIsThere::AWindowWithoutATab,
            Self::ShowTheOneBefore
            | Self::ShowTheOneAfter
            | Self::ShowTheNextToCheck
            | Self::OpenOrCloseTheDrawer
            | Self::Rename => WhatIsThere::AShownTab,
        }
    }

    #[must_use]
    pub fn is_on(self, tabs: TabsForTheMenu) -> bool {
        tabs.there_is >= self.needs()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuItem {
    ForTabs(CommandForTabs),
    OpenTheSettings,
    OpenTheFileOfTheConfiguration,
    AskAnAgentForTheSettings,
    UseTheDefaultConfiguration,
    ChooseTheComputer,
    Quit,
    Copy,
    Paste,
    Find,
    FindACommand,
    ListTheEmoji,
    MakeTheTextLarger,
    MakeTheTextSmaller,
    GoBackToTheDescribedSize,
    MinimiseTheWindow,
    CloseTheWindow,
}

pub const ITEMS_FOR_THE_TEXT: [MenuItem; 3] = [MenuItem::Copy, MenuItem::Paste, MenuItem::Find];

const ALL: [MenuItem; 16] = [
    MenuItem::OpenTheSettings,
    MenuItem::OpenTheFileOfTheConfiguration,
    MenuItem::AskAnAgentForTheSettings,
    MenuItem::UseTheDefaultConfiguration,
    MenuItem::ChooseTheComputer,
    MenuItem::Quit,
    MenuItem::Copy,
    MenuItem::Paste,
    MenuItem::Find,
    MenuItem::FindACommand,
    MenuItem::ListTheEmoji,
    MenuItem::MakeTheTextLarger,
    MenuItem::MakeTheTextSmaller,
    MenuItem::GoBackToTheDescribedSize,
    MenuItem::MinimiseTheWindow,
    MenuItem::CloseTheWindow,
];

impl MenuItem {
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            Self::ForTabs(command) => command.number(),
            Self::UseTheDefaultConfiguration => 1,
            Self::ChooseTheComputer => 2,
            Self::Quit => 3,
            Self::Copy => 4,
            Self::Paste => 5,
            Self::ListTheEmoji => 6,
            Self::MakeTheTextLarger => 7,
            Self::MakeTheTextSmaller => 8,
            Self::GoBackToTheDescribedSize => 9,
            Self::MinimiseTheWindow => 10,
            Self::CloseTheWindow => 11,
            Self::Find => 12,
            Self::OpenTheSettings => 13,
            Self::OpenTheFileOfTheConfiguration => 14,
            Self::AskAnAgentForTheSettings => 15,
            Self::FindACommand => 24,
        }
    }

    #[must_use]
    pub fn numbered(number: u32) -> Option<Self> {
        let for_tabs = ALL_FOR_TABS.map(Self::ForTabs);
        ALL.into_iter()
            .chain(for_tabs)
            .find(|item| item.number() == number)
    }

    #[must_use]
    pub fn title(self, tabs: TabsForTheMenu) -> &'static str {
        match self {
            Self::ForTabs(command) => command.title(tabs),
            Self::OpenTheSettings => "설정…",
            Self::OpenTheFileOfTheConfiguration => "설정 파일 열기",
            Self::AskAnAgentForTheSettings => "Claude에게 설정 맡기기",
            Self::UseTheDefaultConfiguration => "기본 설정 사용",
            Self::ChooseTheComputer => "컴퓨터 선택",
            Self::Quit => "종료",
            Self::Copy => "복사",
            Self::Paste => "붙여넣기",
            Self::Find => "찾기",
            Self::FindACommand => "명령 찾기",
            Self::ListTheEmoji => "이모지 및 기호",
            Self::MakeTheTextLarger => "글자 크게",
            Self::MakeTheTextSmaller => "글자 작게",
            Self::GoBackToTheDescribedSize => "글자 크기 되돌리기",
            Self::MinimiseTheWindow => "윈도우 최소화",
            Self::CloseTheWindow => "윈도우 닫기",
        }
    }

    fn written_key(self) -> Option<&'static str> {
        match self {
            Self::ForTabs(_)
            | Self::OpenTheFileOfTheConfiguration
            | Self::AskAnAgentForTheSettings
            | Self::UseTheDefaultConfiguration
            | Self::ChooseTheComputer
            | Self::FindACommand
            | Self::Quit
            | Self::CloseTheWindow => None,
            Self::OpenTheSettings => Some(KEY_OF_THE_ITEM_FOR_THE_SETTINGS),
            Self::Copy => Some("cmd+c"),
            Self::Paste => Some("cmd+v"),
            Self::Find => Some("cmd+f"),
            Self::ListTheEmoji => Some("cmd+ctrl+space"),
            Self::MakeTheTextLarger => Some("cmd+="),
            Self::MakeTheTextSmaller => Some("cmd+-"),
            Self::GoBackToTheDescribedSize => Some("cmd+0"),
            Self::MinimiseTheWindow => Some("cmd+m"),
        }
    }

    fn command_whose_key_it_shows(self) -> Option<&'static str> {
        match self {
            Self::ForTabs(command) => Some(command.name()),
            Self::FindACommand => Some(NAME_OF_THE_COMMAND_FOR_THE_PALETTE),
            Self::OpenTheSettings
            | Self::OpenTheFileOfTheConfiguration
            | Self::AskAnAgentForTheSettings
            | Self::UseTheDefaultConfiguration
            | Self::ChooseTheComputer
            | Self::Quit
            | Self::Copy
            | Self::Paste
            | Self::Find
            | Self::ListTheEmoji
            | Self::MakeTheTextLarger
            | Self::MakeTheTextSmaller
            | Self::GoBackToTheDescribedSize
            | Self::MinimiseTheWindow
            | Self::CloseTheWindow => None,
        }
    }

    #[must_use]
    pub fn acts_on_a_field(self) -> bool {
        match self {
            Self::Copy | Self::Paste | Self::ListTheEmoji => true,
            Self::ForTabs(_)
            | Self::OpenTheSettings
            | Self::OpenTheFileOfTheConfiguration
            | Self::AskAnAgentForTheSettings
            | Self::UseTheDefaultConfiguration
            | Self::ChooseTheComputer
            | Self::Quit
            | Self::Find
            | Self::FindACommand
            | Self::MakeTheTextLarger
            | Self::MakeTheTextSmaller
            | Self::GoBackToTheDescribedSize
            | Self::MinimiseTheWindow
            | Self::CloseTheWindow => false,
        }
    }

    #[must_use]
    pub fn key(self) -> Option<Combination> {
        if self == Self::Quit {
            return Some(KEY_OF_THE_APP);
        }
        Combination::written(self.written_key()?).ok()
    }

    #[must_use]
    pub fn acts_on_the_main_window(self) -> bool {
        match self {
            Self::OpenTheSettings
            | Self::OpenTheFileOfTheConfiguration
            | Self::AskAnAgentForTheSettings
            | Self::ChooseTheComputer
            | Self::FindACommand
            | Self::MinimiseTheWindow => true,
            Self::ForTabs(_)
            | Self::UseTheDefaultConfiguration
            | Self::Quit
            | Self::Copy
            | Self::Paste
            | Self::Find
            | Self::ListTheEmoji
            | Self::MakeTheTextLarger
            | Self::MakeTheTextSmaller
            | Self::GoBackToTheDescribedSize
            | Self::CloseTheWindow => false,
        }
    }

    #[must_use]
    pub fn puts_something_into_the_window(self) -> bool {
        match self {
            Self::ForTabs(command) => command.needs() == WhatIsThere::AWindowOutOfSight,
            Self::OpenTheSettings
            | Self::AskAnAgentForTheSettings
            | Self::ChooseTheComputer
            | Self::Paste
            | Self::Find
            | Self::FindACommand => true,
            Self::OpenTheFileOfTheConfiguration
            | Self::UseTheDefaultConfiguration
            | Self::Quit
            | Self::Copy
            | Self::ListTheEmoji
            | Self::MakeTheTextLarger
            | Self::MakeTheTextSmaller
            | Self::GoBackToTheDescribedSize
            | Self::MinimiseTheWindow
            | Self::CloseTheWindow => false,
        }
    }

    #[must_use]
    pub fn at(key: &Key) -> Option<Self> {
        let pressed = Combination::pressed(key)?;
        ALL.into_iter().find(|item| item.key() == Some(pressed))
    }
}

fn shown_key_of(item: MenuItem, layers: &Layers) -> (String, Modifiers) {
    let key = match item.command_whose_key_it_shows() {
        Some(command) => layers.key_shown_for(command),
        None => item.key().and_then(|key| layers.key_of_an_item(key)),
    };
    key.map_or_default(|ShownKey { sign, held }| (sign, held))
}

#[must_use]
pub fn menus(is_the_default_chosen: bool, tabs: TabsForTheMenu, layers: &Layers) -> Vec<Menu> {
    let entry = |item: MenuItem| {
        let (key, modifiers) = shown_key_of(item, layers);
        let is_enabled = if let MenuItem::ForTabs(command) = item {
            command.is_on(tabs)
        } else {
            true
        };
        MenuLine::Entry(MenuEntry {
            number: item.number(),
            title: item.title(tabs).to_owned(),
            key,
            modifiers,
            is_checked: item == MenuItem::UseTheDefaultConfiguration && is_the_default_chosen,
            is_enabled,
        })
    };
    let for_tabs = |command| entry(MenuItem::ForTabs(command));
    let menu = |title: &str, lines: Vec<MenuLine>| Menu {
        title: title.to_owned(),
        lines,
    };
    vec![
        menu(
            NAME_OF_THE_APP,
            vec![
                entry(MenuItem::OpenTheSettings),
                entry(MenuItem::OpenTheFileOfTheConfiguration),
                entry(MenuItem::AskAnAgentForTheSettings),
                MenuLine::Separator,
                entry(MenuItem::UseTheDefaultConfiguration),
                entry(MenuItem::ChooseTheComputer),
                MenuLine::Separator,
                entry(MenuItem::Quit),
            ],
        ),
        menu(
            NAME_OF_THE_MENU_FOR_TABS,
            vec![
                for_tabs(CommandForTabs::OpenOne),
                for_tabs(CommandForTabs::OpenOneInAnotherFolder),
                MenuLine::Separator,
                for_tabs(CommandForTabs::ShowTheOneBefore),
                for_tabs(CommandForTabs::ShowTheOneAfter),
                for_tabs(CommandForTabs::ShowTheNextToCheck),
                MenuLine::Separator,
                for_tabs(CommandForTabs::OpenOrCloseTheDrawer),
                for_tabs(CommandForTabs::Rename),
                MenuLine::Separator,
                for_tabs(CommandForTabs::Close),
            ],
        ),
        menu(
            NAME_OF_THE_MENU_FOR_EDITING,
            vec![
                entry(MenuItem::Copy),
                entry(MenuItem::Paste),
                entry(MenuItem::Find),
                MenuLine::Separator,
                entry(MenuItem::ListTheEmoji),
            ],
        ),
        menu(
            NAME_OF_THE_MENU_FOR_THE_VIEW,
            vec![
                entry(MenuItem::FindACommand),
                MenuLine::Separator,
                entry(MenuItem::MakeTheTextLarger),
                entry(MenuItem::MakeTheTextSmaller),
                entry(MenuItem::GoBackToTheDescribedSize),
            ],
        ),
        menu(
            NAME_OF_THE_MENU_FOR_THE_WINDOW,
            vec![
                entry(MenuItem::MinimiseTheWindow),
                entry(MenuItem::CloseTheWindow),
            ],
        ),
    ]
}
