use hanji_configuration::keys::{Combination, HeldKey, KEY_OF_THE_APP, PressedKey};
use hanji_configuration::pipe::order::{Menu, MenuEntry, MenuLine};
use hanji_configuration::pipe::told::{Key, Modifier, Modifiers};

const NAME_OF_THE_APP: &str = "hanji";
const NAME_OF_THE_MENU_FOR_EDITING: &str = "편집";
const NAME_OF_THE_MENU_FOR_THE_VIEW: &str = "보기";
const NAME_OF_THE_MENU_FOR_THE_WINDOW: &str = "윈도우";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuItem {
    OpenTheSettings,
    OpenTheFileOfTheConfiguration,
    AskAnAgentForTheSettings,
    UseTheDefaultConfiguration,
    ChooseTheComputer,
    Quit,
    Copy,
    Paste,
    Find,
    ListTheEmoji,
    MakeTheTextLarger,
    MakeTheTextSmaller,
    GoBackToTheDescribedSize,
    MinimiseTheWindow,
    CloseTheWindow,
}

const ALL: [MenuItem; 15] = [
    MenuItem::OpenTheSettings,
    MenuItem::OpenTheFileOfTheConfiguration,
    MenuItem::AskAnAgentForTheSettings,
    MenuItem::UseTheDefaultConfiguration,
    MenuItem::ChooseTheComputer,
    MenuItem::Quit,
    MenuItem::Copy,
    MenuItem::Paste,
    MenuItem::Find,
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
        }
    }

    #[must_use]
    pub fn numbered(number: u32) -> Option<Self> {
        ALL.into_iter().find(|item| item.number() == number)
    }

    fn title(self) -> &'static str {
        match self {
            Self::OpenTheSettings => "설정…",
            Self::OpenTheFileOfTheConfiguration => "설정 파일 열기",
            Self::AskAnAgentForTheSettings => "에이전트에게 설정 맡기기",
            Self::UseTheDefaultConfiguration => "기본 설정 사용",
            Self::ChooseTheComputer => "컴퓨터 선택",
            Self::Quit => "종료",
            Self::Copy => "복사",
            Self::Paste => "붙여넣기",
            Self::Find => "찾기",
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
            Self::OpenTheFileOfTheConfiguration
            | Self::AskAnAgentForTheSettings
            | Self::UseTheDefaultConfiguration
            | Self::ChooseTheComputer
            | Self::Quit
            | Self::CloseTheWindow => None,
            Self::OpenTheSettings => Some("cmd+,"),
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
            | Self::MinimiseTheWindow => true,
            Self::UseTheDefaultConfiguration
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
    pub fn at(key: &Key) -> Option<Self> {
        let pressed = Combination::pressed(key)?;
        ALL.into_iter().find(|item| item.key() == Some(pressed))
    }
}

fn key_and_modifiers(key: Combination) -> (String, Modifiers) {
    let sign = match key.key {
        PressedKey::Sign(sign) => sign.to_string(),
        PressedKey::Named(_) => " ".to_owned(),
    };
    let held: Vec<Modifier> = HeldKey::ALL
        .into_iter()
        .filter(|held| key.held.hold(*held))
        .map(HeldKey::modifier)
        .collect();
    (sign, Modifiers::of(&held))
}

#[must_use]
pub fn menus(is_the_default_chosen: bool, is_bound: impl Fn(Combination) -> bool) -> Vec<Menu> {
    let entry = |item: MenuItem| {
        let shown = item.key().filter(|key| !is_bound(*key));
        let (key, modifiers) = shown.map_or_default(key_and_modifiers);
        MenuLine::Entry(MenuEntry {
            number: item.number(),
            title: item.title().to_owned(),
            key,
            modifiers,
            is_checked: item == MenuItem::UseTheDefaultConfiguration && is_the_default_chosen,
            is_enabled: true,
        })
    };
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
