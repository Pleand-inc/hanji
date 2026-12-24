use super::{Choice, PartOfTheState, StateWriter, demand, next_bytes};
use crate::app_name::AppName;
use crate::character_sets::{CharacterSet, CharacterSets, Slot};
use crate::cursor::{Cursor, SavedCursor, Stand};
use crate::cursor_look::{CursorLook, CursorShape};
use crate::input_modes::{InputModes, KeyForm, ModifyOtherKeys, MouseForm, MouseReports};
use crate::link_table::LinkNumber;
use crate::look::{Color, Look, Underline};
use crate::look_table::LookNumber;
use crate::place::{Place, Span};
use crate::points::{MOST_POINTS, Points};
use crate::reads::Numbering;
use crate::refusal::Refusal;
use crate::size::Size;
use crate::status_reading::{BlockedOn, Status};
use crate::terminal::ScreenInUse;
use crate::viewer_colors::{Rgb, ViewerColors};

impl Choice for Stand {
    const EVERY: &'static [Self] = &[
        Self::BeforeTheNextCharacter,
        Self::OnTheCharacterInTheLastColumn,
        Self::WrapPending,
    ];
}

impl Choice for ScreenInUse {
    const EVERY: &'static [Self] = &[Self::Main, Self::Alternate];
}

impl Choice for CharacterSet {
    const EVERY: &'static [Self] = &[Self::Ascii, Self::LineDrawing];
}

impl Choice for Slot {
    const EVERY: &'static [Self] = &[Self::First, Self::Second];
}

impl Choice for CursorShape {
    const EVERY: &'static [Self] = &[
        Self::DefaultOfTheViewer,
        Self::Block,
        Self::Underline,
        Self::Bar,
    ];
}

impl Choice for KeyForm {
    const EVERY: &'static [Self] = &[Self::Usual, Self::Application];
}

impl Choice for MouseReports {
    const EVERY: &'static [Self] = &[
        Self::None,
        Self::Presses,
        Self::PressesAndDrags,
        Self::AllMotion,
    ];
}

impl Choice for MouseForm {
    const EVERY: &'static [Self] = &[Self::Usual, Self::Sgr];
}

impl Choice for ModifyOtherKeys {
    const EVERY: &'static [Self] = &[Self::Level0, Self::Level2];
}

impl Choice for Underline {
    const EVERY: &'static [Self] = &[
        Self::None,
        Self::Straight,
        Self::Double,
        Self::Curly,
        Self::Dotted,
        Self::Dashed,
    ];
}

impl Choice for Status {
    const EVERY: &'static [Self] = &[
        Self::Idle,
        Self::Working,
        Self::Done,
        Self::Blocked,
        Self::Error,
    ];
}

impl Choice for BlockedOn {
    const EVERY: &'static [Self] = &[Self::Permission, Self::Question, Self::Auth];
}

impl PartOfTheState for Size {
    fn write_to(&self, state: &mut StateWriter) {
        self.columns.write_to(state);
        self.rows.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let size = Self {
            columns: u16::read_from(state)?,
            rows: u16::read_from(state)?,
        };
        demand(size.is_within_the_limits())?;
        Ok(size)
    }
}

impl PartOfTheState for Place {
    fn write_to(&self, state: &mut StateWriter) {
        self.row.write_to(state);
        self.column.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            row: u16::read_from(state)?,
            column: u16::read_from(state)?,
        })
    }
}

impl PartOfTheState for Span {
    fn write_to(&self, state: &mut StateWriter) {
        self.first.write_to(state);
        self.end.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            first: u16::read_from(state)?,
            end: u16::read_from(state)?,
        })
    }
}

impl PartOfTheState for Numbering {
    fn write_to(&self, state: &mut StateWriter) {
        self.0.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self(u64::read_from(state)?))
    }
}

impl PartOfTheState for LookNumber {
    fn write_to(&self, state: &mut StateWriter) {
        self.number().write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self::of(u16::read_from(state)?))
    }
}

impl PartOfTheState for LinkNumber {
    fn write_to(&self, state: &mut StateWriter) {
        self.number().write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Self::of(u64::read_from(state)?).ok_or(Refusal::NotTaken)
    }
}

impl PartOfTheState for Color {
    fn write_to(&self, state: &mut StateWriter) {
        state.put(&match *self {
            Self::Default => [0; 4],
            Self::OfThePalette(number) => [1, number, 0, 0],
            Self::Direct { red, green, blue } => [2, red, green, blue],
        });
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        match next_bytes(state)? {
            [0, 0, 0, 0] => Ok(Self::Default),
            [1, number, 0, 0] => Ok(Self::OfThePalette(number)),
            [2, red, green, blue] => Ok(Self::Direct { red, green, blue }),
            _ => Err(Refusal::NotTaken),
        }
    }
}

impl PartOfTheState for Look {
    fn write_to(&self, state: &mut StateWriter) {
        self.attributes.write_to(state);
        self.underline.write_to(state);
        self.text.write_to(state);
        self.background.write_to(state);
        self.color_of_the_underline.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            attributes: u8::read_from(state)?,
            underline: Underline::read_from(state)?,
            text: Color::read_from(state)?,
            background: Color::read_from(state)?,
            color_of_the_underline: Color::read_from(state)?,
        })
    }
}

impl PartOfTheState for CharacterSets {
    fn write_to(&self, state: &mut StateWriter) {
        self.first.write_to(state);
        self.second.write_to(state);
        self.in_use.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            first: CharacterSet::read_from(state)?,
            second: CharacterSet::read_from(state)?,
            in_use: Slot::read_from(state)?,
        })
    }
}

impl PartOfTheState for Cursor {
    fn write_to(&self, state: &mut StateWriter) {
        self.place.write_to(state);
        self.stand.write_to(state);
        self.came_into_the_row_by_the_wrap.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            place: Place::read_from(state)?,
            stand: Stand::read_from(state)?,
            came_into_the_row_by_the_wrap: bool::read_from(state)?,
        })
    }
}

impl PartOfTheState for SavedCursor {
    fn write_to(&self, state: &mut StateWriter) {
        self.place.write_to(state);
        self.stand.write_to(state);
        self.came_into_the_row_by_the_wrap.write_to(state);
        self.look.write_to(state);
        self.sets.write_to(state);
        self.places_count_from_the_margins.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            place: Place::read_from(state)?,
            stand: Stand::read_from(state)?,
            came_into_the_row_by_the_wrap: bool::read_from(state)?,
            look: Look::read_from(state)?,
            sets: CharacterSets::read_from(state)?,
            places_count_from_the_margins: bool::read_from(state)?,
        })
    }
}

impl PartOfTheState for CursorLook {
    fn write_to(&self, state: &mut StateWriter) {
        self.is_shown.write_to(state);
        self.shape.write_to(state);
        self.blinks.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            is_shown: bool::read_from(state)?,
            shape: CursorShape::read_from(state)?,
            blinks: bool::read_from(state)?,
        })
    }
}

impl PartOfTheState for InputModes {
    fn write_to(&self, state: &mut StateWriter) {
        self.cursor_keys.write_to(state);
        self.keypad.write_to(state);
        self.mouse.write_to(state);
        self.mouse_form.write_to(state);
        self.wheel_sends_cursor_keys.write_to(state);
        self.focus_is_reported.write_to(state);
        self.paste_is_marked.write_to(state);
        self.modify_other_keys.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            cursor_keys: KeyForm::read_from(state)?,
            keypad: KeyForm::read_from(state)?,
            mouse: MouseReports::read_from(state)?,
            mouse_form: MouseForm::read_from(state)?,
            wheel_sends_cursor_keys: bool::read_from(state)?,
            focus_is_reported: bool::read_from(state)?,
            paste_is_marked: bool::read_from(state)?,
            modify_other_keys: ModifyOtherKeys::read_from(state)?,
        })
    }
}

impl PartOfTheState for Rgb {
    fn write_to(&self, state: &mut StateWriter) {
        state.put(&[self.red, self.green, self.blue]);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let [red, green, blue] = next_bytes(state)?;
        Ok(Self { red, green, blue })
    }
}

impl PartOfTheState for ViewerColors {
    fn write_to(&self, state: &mut StateWriter) {
        self.text.write_to(state);
        self.background.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            text: Option::read_from(state)?,
            background: Option::read_from(state)?,
        })
    }
}

impl PartOfTheState for Points {
    fn write_to(&self, state: &mut StateWriter) {
        state.put_a_count(self.as_slice().len());
        for point in self.as_slice() {
            point.write_to(state);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let mut points = Self::default();
        for _ in 0..super::count_of_at_most(state, MOST_POINTS)? {
            points.push(char::read_from(state)?);
        }
        Ok(points)
    }
}

impl PartOfTheState for AppName {
    fn write_to(&self, state: &mut StateWriter) {
        state.put_with_the_length(self.as_str().as_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let name = super::bytes_of_at_most(state, Self::MOST_SIGNS)?;
        Self::named_by(&name).ok_or(Refusal::NotTaken)
    }
}
