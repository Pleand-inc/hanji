use hanji_configuration::pipe::order::KeyFromEveryApp;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Asked {
    HoldTheKeys(Vec<KeyFromEveryApp>),
    AskWindowsAgain,
    ShowOrHide,
}

impl Asked {
    #[must_use]
    pub fn needs_the_quick_terminal(&self) -> bool {
        match self {
            Self::HoldTheKeys(keys) => !keys.is_empty(),
            Self::AskWindowsAgain => false,
            Self::ShowOrHide => true,
        }
    }
}
