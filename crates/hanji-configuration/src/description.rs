use crate::terminal::colors::Appearances;

pub const POINTS_WITHOUT_A_SETTING: f32 = 14.0;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct FontOptions {
    pub families: Vec<String>,
    pub size: Option<f32>,
}

impl FontOptions {
    #[must_use]
    pub fn points(&self) -> f32 {
        self.size.unwrap_or(POINTS_WITHOUT_A_SETTING)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CursorShape {
    Block,
    Bar,
    Underline,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CursorOptions {
    pub shape: CursorShape,
    pub blinks: bool,
}

impl Default for CursorOptions {
    fn default() -> Self {
        Self {
            shape: CursorShape::Block,
            blinks: false,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Description {
    pub fonts: FontOptions,
    pub margin_of_a_terminal: f32,
    pub appearances: Appearances,
    pub cursor: CursorOptions,
}
