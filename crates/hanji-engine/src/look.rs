#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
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

impl Color {
    fn bits(self) -> u32 {
        u32::from_le_bytes(match self {
            Self::Default => [0; 4],
            Self::OfThePalette(number) => [1, number, 0, 0],
            Self::Direct { red, green, blue } => [2, red, green, blue],
        })
    }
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

impl Underline {
    fn bits(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Straight => 1,
            Self::Double => 2,
            Self::Curly => 3,
            Self::Dotted => 4,
            Self::Dashed => 5,
        }
    }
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
pub struct Look {
    pub(crate) attributes: u8,
    pub underline: Underline,
    pub text: Color,
    pub background: Color,
    pub color_of_the_underline: Color,
}

impl Look {
    #[must_use]
    pub fn has(self, attribute: Attribute) -> bool {
        self.attributes & attribute.bit() != 0
    }

    #[must_use]
    pub fn with(self, attribute: Attribute) -> Self {
        Self {
            attributes: self.attributes | attribute.bit(),
            ..self
        }
    }

    #[must_use]
    pub fn without(self, attribute: Attribute) -> Self {
        Self {
            attributes: self.attributes & !attribute.bit(),
            ..self
        }
    }

    pub(crate) fn of_an_emptied_cell(self) -> Self {
        Self {
            background: self.background,
            ..Self::default()
        }
    }

    pub(crate) fn bits(self) -> [u64; 2] {
        let colors = u64::from(self.text.bits()) << u32::BITS | u64::from(self.background.bits());
        let attributes = u32::from(self.attributes) << u8::BITS | u32::from(self.underline.bits());
        [
            colors,
            u64::from(self.color_of_the_underline.bits()) << u32::BITS | u64::from(attributes),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::{Attribute, Color, Look, Underline};
    use std::collections::BTreeSet;

    #[test]
    fn looks_that_differ_in_one_part_differ_in_their_bits() {
        let colors = [
            Color::OfThePalette(0),
            Color::OfThePalette(1),
            Color::Direct {
                red: 0,
                green: 0,
                blue: 0,
            },
            Color::Direct {
                red: 1,
                green: 0,
                blue: 0,
            },
            Color::Direct {
                red: 0,
                green: 1,
                blue: 0,
            },
            Color::Direct {
                red: 0,
                green: 0,
                blue: 1,
            },
        ];
        let underlines = [
            Underline::Straight,
            Underline::Double,
            Underline::Curly,
            Underline::Dotted,
            Underline::Dashed,
        ];
        let usual = Look::default();
        let looks: Vec<Look> = [
            usual,
            usual.with(Attribute::Bold),
            usual.with(Attribute::Overlined),
        ]
        .into_iter()
        .chain(underlines.map(|underline| Look { underline, ..usual }))
        .chain(colors.map(|text| Look { text, ..usual }))
        .chain(colors.map(|background| Look {
            background,
            ..usual
        }))
        .chain(colors.map(|color_of_the_underline| Look {
            color_of_the_underline,
            ..usual
        }))
        .collect();
        let bits: BTreeSet<[u64; 2]> = looks.iter().map(|look| look.bits()).collect();
        assert_eq!(bits.len(), looks.len());
    }
}
