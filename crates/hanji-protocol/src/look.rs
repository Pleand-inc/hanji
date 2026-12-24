use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum Color {
    #[default]
    Default,
    OfThePalette(u8),
    Direct {
        red: u8,
        green: u8,
        blue: u8,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum Underline {
    #[default]
    None,
    Straight,
    Double,
    Curly,
    Dotted,
    Dashed,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Attribute {
    Bold,
    Faint,
    Italic,
    Blinking,
    Reversed,
    Hidden,
    StruckOut,
    Overlined,
}

impl Attribute {
    const fn bit(self) -> u8 {
        match self {
            Self::Bold => 1,
            Self::Faint => 1 << 1,
            Self::Italic => 1 << 2,
            Self::Blinking => 1 << 3,
            Self::Reversed => 1 << 4,
            Self::Hidden => 1 << 5,
            Self::StruckOut => 1 << 6,
            Self::Overlined => 1 << 7,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Attributes(u8);

impl Attributes {
    #[must_use]
    pub const fn have(self, attribute: Attribute) -> bool {
        self.0 & attribute.bit() != 0
    }

    #[must_use]
    pub const fn with(self, attribute: Attribute) -> Self {
        Self(self.0 | attribute.bit())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Look {
    pub attributes: Attributes,
    pub underline: Underline,
    pub text: Color,
    pub background: Color,
    pub color_of_the_underline: Color,
}
