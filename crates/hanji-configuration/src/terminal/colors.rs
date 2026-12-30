use crate::pipe::shape::Color;
use crate::pipe::told::Appearance;
use crate::terminal::look::ColorOfACell;
use crate::whole_numbers::nearest_whole;

const FIRST_OF_THE_CUBE: u8 = 16;
const FIRST_OF_THE_GREYS: u8 = 232;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    #[must_use]
    pub fn opaque(self) -> Color {
        Color {
            red: self.red,
            green: self.green,
            blue: self.blue,
            alpha: u8::MAX,
        }
    }

    #[must_use]
    pub fn with_an_opacity_of(self, opacity: f32) -> Color {
        let alpha = nearest_whole(opacity * f32::from(u8::MAX));
        Color {
            alpha: u8::try_from(alpha).unwrap_or(u8::MAX),
            ..self.opaque()
        }
    }

    #[must_use]
    pub fn mixed_with(self, other: Self, part_of_the_other: f32) -> Self {
        let mixed = |own: u8, of_the_other: u8| {
            let own = f32::from(own);
            let whole =
                nearest_whole((f32::from(of_the_other) - own).mul_add(part_of_the_other, own));
            u8::try_from(whole).unwrap_or(u8::MAX)
        };
        Self {
            red: mixed(self.red, other.red),
            green: mixed(self.green, other.green),
            blue: mixed(self.blue, other.blue),
        }
    }

    #[must_use]
    pub fn halfway_to(self, other: Self) -> Self {
        Self {
            red: self.red.midpoint(other.red),
            green: self.green.midpoint(other.green),
            blue: self.blue.midpoint(other.blue),
        }
    }

    fn distance_to(self, other: Self) -> u16 {
        u16::from(self.red.abs_diff(other.red))
            + u16::from(self.green.abs_diff(other.green))
            + u16::from(self.blue.abs_diff(other.blue))
    }

    #[must_use]
    pub fn farther_of(self, one: Self, other: Self) -> Self {
        if self.distance_to(one) >= self.distance_to(other) {
            one
        } else {
            other
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Colors {
    pub text: Rgb,
    pub bold: Option<Rgb>,
    pub background: Rgb,
    pub cursor: Rgb,
    pub cursor_text: Option<Rgb>,
    pub selection: Rgb,
    pub selection_text: Option<Rgb>,
    pub named: [Rgb; 16],
}

impl Colors {
    #[must_use]
    pub fn of(&self, color: ColorOfACell) -> Option<Rgb> {
        match color {
            ColorOfACell::Default => None,
            ColorOfACell::OfThePalette(number) => Some(self.of_the_palette(number)),
            ColorOfACell::Direct { red, green, blue } => Some(Rgb { red, green, blue }),
        }
    }

    fn of_the_palette(&self, number: u8) -> Rgb {
        if let Some(named) = self.named.get(usize::from(number)) {
            *named
        } else if number < FIRST_OF_THE_GREYS {
            let place = number.saturating_sub(FIRST_OF_THE_CUBE);
            Rgb {
                red: level_of_the_cube(place / 36),
                green: level_of_the_cube(place / 6 % 6),
                blue: level_of_the_cube(place % 6),
            }
        } else {
            let level = 8 + 10 * (number - FIRST_OF_THE_GREYS);
            Rgb::new(level, level, level)
        }
    }
}

fn level_of_the_cube(step: u8) -> u8 {
    if step == 0 { 0 } else { 55 + 40 * step }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Appearances {
    pub light: Colors,
    pub dark: Colors,
    pub opacity: f32,
    pub bold_is_bright: bool,
}

impl Appearances {
    #[must_use]
    pub fn of(&self, appearance: Appearance) -> &Colors {
        match appearance {
            Appearance::Light => &self.light,
            Appearance::Dark => &self.dark,
        }
    }
}

const NAMED_WITHOUT_A_CONFIGURATION: [Rgb; 16] = [
    Rgb::new(0, 0, 0),
    Rgb::new(194, 54, 33),
    Rgb::new(37, 130, 36),
    Rgb::new(145, 110, 0),
    Rgb::new(46, 88, 200),
    Rgb::new(160, 50, 160),
    Rgb::new(20, 125, 140),
    Rgb::new(150, 150, 150),
    Rgb::new(100, 100, 100),
    Rgb::new(222, 80, 60),
    Rgb::new(60, 165, 60),
    Rgb::new(180, 140, 20),
    Rgb::new(90, 130, 235),
    Rgb::new(195, 90, 195),
    Rgb::new(50, 160, 175),
    Rgb::new(235, 235, 235),
];

impl Default for Appearances {
    fn default() -> Self {
        let light = Colors {
            text: Rgb::new(29, 29, 31),
            bold: None,
            background: Rgb::new(255, 255, 255),
            cursor: Rgb::new(29, 29, 31),
            cursor_text: None,
            selection: Rgb::new(179, 215, 255),
            selection_text: None,
            named: NAMED_WITHOUT_A_CONFIGURATION,
        };
        let dark = Colors {
            text: Rgb::new(230, 230, 232),
            bold: None,
            background: Rgb::new(28, 28, 30),
            cursor: Rgb::new(230, 230, 232),
            cursor_text: None,
            selection: Rgb::new(63, 99, 139),
            selection_text: None,
            named: NAMED_WITHOUT_A_CONFIGURATION,
        };
        Self {
            light,
            dark,
            opacity: 1.0,
            bold_is_bright: false,
        }
    }
}
