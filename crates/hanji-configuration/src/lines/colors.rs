use crate::options::COLORS_OF_A_PALETTE;
use crate::terminal::colors::{Colors, Rgb};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorOfTheTerminals {
    Foreground,
    Background,
    Cursor,
    Selection,
    Named(usize),
}

impl ColorOfTheTerminals {
    #[must_use]
    pub fn all() -> Vec<Self> {
        [
            Self::Foreground,
            Self::Background,
            Self::Cursor,
            Self::Selection,
        ]
        .into_iter()
        .chain((0..COLORS_OF_A_PALETTE).map(Self::Named))
        .collect()
    }

    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Foreground => "terminal-foreground".to_owned(),
            Self::Background => "terminal-background".to_owned(),
            Self::Cursor => "terminal-cursor".to_owned(),
            Self::Selection => "terminal-selection".to_owned(),
            Self::Named(number) => format!("terminal-color-{number}"),
        }
    }

    pub fn place_in(self, colors: &mut Colors) -> Option<&mut Rgb> {
        match self {
            Self::Foreground => Some(&mut colors.text),
            Self::Background => Some(&mut colors.background),
            Self::Cursor => Some(&mut colors.cursor),
            Self::Selection => Some(&mut colors.selection),
            Self::Named(number) => colors.named.get_mut(number),
        }
    }
}
