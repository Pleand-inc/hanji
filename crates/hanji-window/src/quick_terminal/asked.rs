use hanji_configuration::pipe::order::KeyFromEveryApp;
use hanji_configuration::quick_terminal::QuickTerminalOptions;

#[derive(Clone, PartialEq, Debug)]
pub enum Asked {
    UseTheOptions(QuickTerminalOptions),
    HoldTheKeys(Vec<KeyFromEveryApp>),
    AskWindowsAgain,
    ShowOrHide,
}

impl Asked {
    #[must_use]
    pub fn needs_the_quick_terminal(&self) -> bool {
        match self {
            Self::HoldTheKeys(keys) => !keys.is_empty(),
            Self::UseTheOptions(_) | Self::AskWindowsAgain => false,
            Self::ShowOrHide => true,
        }
    }
}
