use super::joining::Joining;
use super::{
    Cursor, Failure, LastCharacter, MOST_BYTES_OF_A_COPIED_TEXT, Modes, Pen, Picture, Points,
    Screen, ScreenInUse, Size, Span, Terminal, every_row_of,
};
use crate::cursor::Stand;
use crate::grid::Grid;
use crate::history::History;
use crate::keyboard_stack::KeyboardStack;
use crate::look::Look;
use crate::refusal::Refusal;
use crate::state::{
    Choice, PartOfTheState, StateWriter, demand, line_of_at_most, text_of_at_most, when_it_is_there,
};
use crate::title::MOST_BYTES_OF_A_TITLE;

const FORM: u32 = 1;
const FEWEST_ROWS_BETWEEN_THE_MARGINS: u16 = 2;

impl Terminal {
    pub fn write_the_state(&self) -> Result<Vec<u8>, Failure> {
        let mut counted = StateWriter::default();
        self.write_to(&mut counted);
        let mut state = StateWriter::with_room_for(counted.count()).map_err(Failure::NoMemory)?;
        self.write_to(&mut state);
        Ok(state.into_bytes())
    }

    pub fn read_the_state(state: &[u8]) -> Result<Self, Failure> {
        let mut left = state;
        match terminal_in(&mut left) {
            Ok(terminal) => Ok(terminal),
            Err(Refusal::NotTaken) => Err(Failure::StateNotRead),
            Err(Refusal::NoMemory(cause)) => Err(Failure::NoMemory(cause)),
        }
    }

    fn write_to(&self, state: &mut StateWriter) {
        FORM.write_to(state);
        self.size.write_to(state);
        self.looks.write_to(state);
        self.links.write_to(state);
        self.history.write_to(state);
        self.main.write_to(state);
        self.alternate.write_to(state);
        self.in_use.write_to(state);
        self.cursor.write_to(state);
        self.cursor_left_on_the_main_screen.write_to(state);
        self.pen.look().write_to(state);
        self.sets.write_to(state);
        self.modes.write_to(state);
        self.margins.write_to(state);
        self.tab_stops.write_to(state);
        self.last_character.write_to(state);
        self.joining.write_to(state);
        self.open_link.write_to(state);
        self.reader.write_to(state);
        self.input_modes.write_to(state);
        self.cursor_look.write_to(state);
        self.number_of_the_last_change.write_to(state);
        self.held_picture.write_to(state);
        self.entry_of_the_alternate_screen.write_to(state);
        self.start_of_the_command.write_to(state);
        self.viewer_colors.write_to(state);
        self.replies.write_to(state);
        state.put_with_the_length(self.title.as_bytes());
        self.directory.write_to(state);
        state.put_a_text_or_none(self.copied_text.as_deref());
        self.bell_rang.write_to(state);
        self.statuses.write_to(state);
        self.lacked_memory.write_to(state);
    }

    fn keeps_its_rules(&self) -> bool {
        self.size.holds(self.cursor)
            && (self.modes.wraps || self.cursor.stand != Stand::WrapPending)
            && self.size.holds(self.cursor_left_on_the_main_screen)
            && are_margins_in(self.size, self.margins)
            && self.names_only_what_there_is()
            && self.held_rows_belong_to_the_picture()
            && [&self.main.grid, &self.alternate.grid]
                .iter()
                .all(|grid| grid.every_change_came_by(self.number_of_the_last_change))
    }

    fn names_only_what_there_is(&self) -> bool {
        self.open_link.is_none_or(|link| self.links.has_begun(link))
            && self.history.names_only(&self.looks, &self.links)
            && [&self.main.grid, &self.alternate.grid]
                .iter()
                .flat_map(|grid| grid.rows())
                .all(|row| row.names_only(&self.looks, &self.links))
    }

    fn held_rows_belong_to_the_picture(&self) -> bool {
        let screen_that_is_held = self.held_picture.map(|picture| picture.screen);
        let is_held_as_told = ScreenInUse::EVERY.iter().all(|screen| {
            self.screen_named(*screen).grid.is_held() == (screen_that_is_held == Some(*screen))
        });
        is_held_as_told
            && self.held_picture.is_none_or(|picture| {
                picture.number <= self.number_of_the_last_change
                    && self.size.has_the_place(picture.cursor)
                    && (picture.numbering != self.history.numbering()
                        || picture.end_of_the_history <= self.history.number_after_the_last_row())
            })
    }
}

fn terminal_in(state: &mut &[u8]) -> Result<Terminal, Refusal> {
    demand(u32::read_from(state)? == FORM)?;
    let size = Size::read_from(state)?;
    let terminal = Terminal {
        size,
        looks: PartOfTheState::read_from(state)?,
        links: PartOfTheState::read_from(state)?,
        history: History::read_from(state, size.columns)?,
        main: Screen::read_from(state, size)?,
        alternate: Screen::read_from(state, size)?,
        in_use: PartOfTheState::read_from(state)?,
        cursor: PartOfTheState::read_from(state)?,
        cursor_left_on_the_main_screen: PartOfTheState::read_from(state)?,
        pen: Pen::with(Look::read_from(state)?),
        sets: PartOfTheState::read_from(state)?,
        modes: PartOfTheState::read_from(state)?,
        margins: PartOfTheState::read_from(state)?,
        tab_stops: PartOfTheState::read_from(state)?,
        last_character: PartOfTheState::read_from(state)?,
        joining: PartOfTheState::read_from(state)?,
        open_link: PartOfTheState::read_from(state)?,
        reader: PartOfTheState::read_from(state)?,
        input_modes: PartOfTheState::read_from(state)?,
        cursor_look: PartOfTheState::read_from(state)?,
        number_of_the_last_change: PartOfTheState::read_from(state)?,
        held_picture: PartOfTheState::read_from(state)?,
        entry_of_the_alternate_screen: PartOfTheState::read_from(state)?,
        start_of_the_command: PartOfTheState::read_from(state)?,
        viewer_colors: PartOfTheState::read_from(state)?,
        replies: PartOfTheState::read_from(state)?,
        title: line_of_at_most(state, MOST_BYTES_OF_A_TITLE)?,
        directory: PartOfTheState::read_from(state)?,
        copied_text: when_it_is_there(state, copied_text_in)?,
        bell_rang: PartOfTheState::read_from(state)?,
        statuses: PartOfTheState::read_from(state)?,
        lacked_memory: PartOfTheState::read_from(state)?,
    };
    demand(state.is_empty() && terminal.keeps_its_rules())?;
    Ok(terminal)
}

fn copied_text_in(state: &mut &[u8]) -> Result<String, Refusal> {
    let text = text_of_at_most(state, MOST_BYTES_OF_A_COPIED_TEXT)?;
    demand(!text.is_empty())?;
    Ok(text)
}

impl Size {
    fn holds(self, cursor: Cursor) -> bool {
        let stands_where_it_may = match cursor.stand {
            Stand::BeforeTheNextCharacter => true,
            Stand::OnTheCharacterInTheLastColumn | Stand::WrapPending => {
                cursor.place.column == self.last_column()
            }
        };
        self.has_the_place(cursor.place) && stands_where_it_may
    }
}

fn are_margins_in(size: Size, margins: Span) -> bool {
    margins == every_row_of(size)
        || (margins.end <= size.rows && FEWEST_ROWS_BETWEEN_THE_MARGINS <= margins.count())
}

impl Screen {
    fn write_to(&self, state: &mut StateWriter) {
        self.grid.write_to(state);
        self.saved_cursor.write_to(state);
        self.keyboard.write_to(state);
    }

    fn read_from(state: &mut &[u8], size: Size) -> Result<Self, Refusal> {
        let screen = Self {
            grid: Grid::read_from(state, size)?,
            saved_cursor: Option::read_from(state)?,
            keyboard: KeyboardStack::read_from(state)?,
        };
        demand(
            screen
                .saved_cursor
                .is_none_or(|saved| Size::LARGEST.has_the_place(saved.place)),
        )?;
        Ok(screen)
    }
}

impl Choice for Joining {
    const EVERY: &'static [Self] = &[Self::IntoClusters, Self::Off];
}

impl PartOfTheState for Modes {
    fn write_to(&self, state: &mut StateWriter) {
        self.wraps.write_to(state);
        self.inserts.write_to(state);
        self.places_count_from_the_margins.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            wraps: bool::read_from(state)?,
            inserts: bool::read_from(state)?,
            places_count_from_the_margins: bool::read_from(state)?,
        })
    }
}

impl PartOfTheState for LastCharacter {
    fn write_to(&self, state: &mut StateWriter) {
        self.points.write_to(state);
        self.cells.write_to(state);
        self.lacks_points.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let last = Self {
            points: Points::read_from(state)?,
            cells: u8::read_from(state)?,
            lacks_points: bool::read_from(state)?,
        };
        let points = last.points.as_slice();
        demand((1..=2).contains(&last.cells) && !points.is_empty())?;
        demand(!points.iter().any(|point| point.is_control()))?;
        Ok(last)
    }
}

impl PartOfTheState for Picture {
    fn write_to(&self, state: &mut StateWriter) {
        self.number.write_to(state);
        self.screen.write_to(state);
        self.cursor.write_to(state);
        self.cursor_look.write_to(state);
        self.numbering.write_to(state);
        self.end_of_the_history.write_to(state);
        self.last_row_of_the_history_goes_on.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            number: u64::read_from(state)?,
            screen: PartOfTheState::read_from(state)?,
            cursor: PartOfTheState::read_from(state)?,
            cursor_look: PartOfTheState::read_from(state)?,
            numbering: PartOfTheState::read_from(state)?,
            end_of_the_history: u64::read_from(state)?,
            last_row_of_the_history_goes_on: bool::read_from(state)?,
        })
    }
}
