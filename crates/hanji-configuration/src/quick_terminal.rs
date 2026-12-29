use crate::pipe::fault::Fault;

const PERCENT_WITHOUT_A_SETTING: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    pub const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Top => ":top",
            Self::Bottom => ":bottom",
            Self::Left => ":left",
            Self::Right => ":right",
        }
    }

    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Self::Top => 1,
            Self::Bottom => 2,
            Self::Left => 3,
            Self::Right => 4,
        }
    }

    pub fn numbered(number: u8) -> Result<Self, Fault> {
        Self::ALL
            .into_iter()
            .find(|edge| edge.number() == number)
            .ok_or(Fault::NotAValue(number))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PlaceAtAnEdge {
    pub edge: Edge,
    pub percent: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct QuickTerminalOptions {
    pub place: PlaceAtAnEdge,
    pub hides_without_the_keyboard: bool,
}

impl Default for QuickTerminalOptions {
    fn default() -> Self {
        Self {
            place: PlaceAtAnEdge {
                edge: Edge::Top,
                percent: PERCENT_WITHOUT_A_SETTING,
            },
            hides_without_the_keyboard: true,
        }
    }
}
