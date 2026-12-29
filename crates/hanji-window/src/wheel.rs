const TURN_OF_A_NOTCH: f32 = 120.0;
const SCREEN_AS_A_SIGNED_NUMBER: i64 = -1;
const SCREEN_AS_AN_UNSIGNED_NUMBER: i64 = 0xFFFF_FFFF;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Notch {
    Lines(u16),
    Screen,
}

impl Default for Notch {
    fn default() -> Self {
        Self::Lines(3)
    }
}

impl Notch {
    #[must_use]
    pub fn read(setting: &str) -> Option<Self> {
        match setting.parse().ok()? {
            SCREEN_AS_A_SIGNED_NUMBER | SCREEN_AS_AN_UNSIGNED_NUMBER => Some(Self::Screen),
            lines => u16::try_from(lines).ok().map(Self::Lines),
        }
    }

    #[must_use]
    pub fn lines_of(self, turn: i16, rows_of_the_screen: u16) -> f32 {
        let lines = match self {
            Self::Lines(lines) => lines,
            Self::Screen => rows_of_the_screen,
        };
        f32::from(turn) * f32::from(lines) / TURN_OF_A_NOTCH
    }
}

#[must_use]
pub fn rows_that_fit(height_in_pixels: u16, row_in_pixels: u16) -> u16 {
    height_in_pixels
        .checked_div(row_in_pixels)
        .unwrap_or_default()
}
