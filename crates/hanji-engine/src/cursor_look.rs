#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CursorShape {
    #[default]
    DefaultOfTheViewer,
    Block,
    Underline,
    Bar,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CursorLook {
    pub is_shown: bool,
    pub shape: CursorShape,
    pub blinks: bool,
}

impl Default for CursorLook {
    fn default() -> Self {
        Self {
            is_shown: true,
            shape: CursorShape::default(),
            blinks: false,
        }
    }
}

impl CursorLook {
    pub(crate) fn with_the_shape_numbered(self, number: u16) -> Self {
        let (shape, blinks) = match number {
            0 => (CursorShape::DefaultOfTheViewer, false),
            1 => (CursorShape::Block, true),
            2 => (CursorShape::Block, false),
            3 => (CursorShape::Underline, true),
            4 => (CursorShape::Underline, false),
            5 => (CursorShape::Bar, true),
            6 => (CursorShape::Bar, false),
            _ => return self,
        };
        Self {
            shape,
            blinks,
            ..self
        }
    }

    pub(crate) fn number_of_the_shape(self) -> u8 {
        let steady = match self.shape {
            CursorShape::DefaultOfTheViewer => return 0,
            CursorShape::Block => 2,
            CursorShape::Underline => 4,
            CursorShape::Bar => 6,
        };
        steady - u8::from(self.blinks)
    }
}
