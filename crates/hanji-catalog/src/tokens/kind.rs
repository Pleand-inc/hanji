use crate::property::Property;
use crate::tokens::written::TableName;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    TextColor,
    BackgroundColor,
    BorderColor,
    TextSize,
    Side,
    Spacing,
    Radius,
}

impl Kind {
    pub const ALL: [Self; 7] = [
        Self::TextColor,
        Self::BackgroundColor,
        Self::BorderColor,
        Self::TextSize,
        Self::Side,
        Self::Spacing,
        Self::Radius,
    ];

    #[must_use]
    pub fn start(self) -> &'static str {
        match self {
            Self::TextColor => "color-text-",
            Self::BackgroundColor => "color-background-",
            Self::BorderColor => "color-border-",
            Self::TextSize => "text-",
            Self::Side => "size-",
            Self::Spacing => "spacing-",
            Self::Radius => "radius-",
        }
    }

    #[must_use]
    pub fn of(token: &str) -> Option<Self> {
        let mut kinds = Self::ALL.into_iter();
        kinds.find(|kind| token.starts_with(kind.start()))
    }

    #[must_use]
    pub fn stands_in(self, table: TableName) -> bool {
        match self {
            Self::TextColor | Self::BackgroundColor | Self::BorderColor => table.holds_colors(),
            Self::TextSize | Self::Side | Self::Spacing | Self::Radius => !table.holds_colors(),
        }
    }

    #[must_use]
    pub fn properties(self) -> &'static [Property] {
        match self {
            Self::TextColor => &[Property::Color],
            Self::BackgroundColor => &[
                Property::Background,
                Property::HoverBackground,
                Property::PressedBackground,
            ],
            Self::BorderColor => &[
                Property::Border,
                Property::BorderTop,
                Property::BorderBottom,
                Property::BorderLeft,
                Property::BorderRight,
                Property::FocusBorder,
            ],
            Self::TextSize => &[Property::Size],
            Self::Side => &[Property::Width, Property::Height],
            Self::Spacing => &[Property::Padding, Property::Gap],
            Self::Radius => &[Property::Radius],
        }
    }
}
