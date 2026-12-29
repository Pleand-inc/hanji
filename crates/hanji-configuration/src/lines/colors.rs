use crate::lines::meaning::TakenByAColor;
use crate::options::COLORS_OF_A_PALETTE;
use crate::terminal::colors::{Colors, Rgb};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorOfTheTerminals {
    Foreground,
    Bold,
    Background,
    Cursor,
    CursorText,
    Selection,
    SelectionText,
    Named(usize),
}

impl ColorOfTheTerminals {
    #[must_use]
    pub fn all() -> Vec<Self> {
        [
            Self::Foreground,
            Self::Bold,
            Self::Background,
            Self::Cursor,
            Self::CursorText,
            Self::Selection,
            Self::SelectionText,
        ]
        .into_iter()
        .chain((0..COLORS_OF_A_PALETTE).map(Self::Named))
        .collect()
    }

    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Foreground => "terminal-foreground".to_owned(),
            Self::Bold => "terminal-bold".to_owned(),
            Self::Background => "terminal-background".to_owned(),
            Self::Cursor => "terminal-cursor".to_owned(),
            Self::CursorText => "terminal-cursor-text".to_owned(),
            Self::Selection => "terminal-selection".to_owned(),
            Self::SelectionText => "terminal-selection-text".to_owned(),
            Self::Named(number) => format!("terminal-color-{number}"),
        }
    }

    #[must_use]
    pub fn taken(self) -> TakenByAColor {
        match self {
            Self::Bold | Self::CursorText | Self::SelectionText => TakenByAColor::ColorOrOff,
            Self::Foreground
            | Self::Background
            | Self::Cursor
            | Self::Selection
            | Self::Named(_) => TakenByAColor::Color,
        }
    }

    #[must_use]
    pub fn color_in(self, colors: &Colors) -> Option<Rgb> {
        match self {
            Self::Foreground => Some(colors.text),
            Self::Bold => colors.bold,
            Self::Background => Some(colors.background),
            Self::Cursor => Some(colors.cursor),
            Self::CursorText => colors.cursor_text,
            Self::Selection => Some(colors.selection),
            Self::SelectionText => colors.selection_text,
            Self::Named(number) => colors.named.get(number).copied(),
        }
    }

    pub fn put_into(self, colors: &mut Colors, color: Option<Rgb>) {
        match self {
            Self::Foreground => colors.text = color.unwrap_or(colors.text),
            Self::Bold => colors.bold = color,
            Self::Background => colors.background = color.unwrap_or(colors.background),
            Self::Cursor => colors.cursor = color.unwrap_or(colors.cursor),
            Self::CursorText => colors.cursor_text = color,
            Self::Selection => colors.selection = color.unwrap_or(colors.selection),
            Self::SelectionText => colors.selection_text = color,
            Self::Named(number) => {
                if let Some(place) = colors.named.get_mut(number) {
                    *place = color.unwrap_or(*place);
                }
            }
        }
    }
}
