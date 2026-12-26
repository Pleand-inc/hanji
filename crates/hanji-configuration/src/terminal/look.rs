#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum ColorOfACell {
    #[default]
    Default,
    OfThePalette(u8),
    Direct {
        red: u8,
        green: u8,
        blue: u8,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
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
    fn bit(self) -> u8 {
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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Attributes {
    bits: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Look {
    pub attributes: Attributes,
    pub underline: Underline,
    pub text: ColorOfACell,
    pub background: ColorOfACell,
    pub color_of_the_underline: ColorOfACell,
}

impl Look {
    #[must_use]
    pub fn has(self, attribute: Attribute) -> bool {
        self.attributes.bits & attribute.bit() != 0
    }

    #[must_use]
    pub fn with(self, attribute: Attribute) -> Self {
        Self {
            attributes: Attributes {
                bits: self.attributes.bits | attribute.bit(),
            },
            ..self
        }
    }
}
