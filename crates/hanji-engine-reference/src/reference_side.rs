use hanji_engine::terminal::{Attribute, Color, Kind, Look, Place, ScreenInUse, Size, Underline};
use libghostty_vt::grid_ref::GridRef;
use libghostty_vt::mode::Mode;
use libghostty_vt::point::{Coordinate, Point};
use libghostty_vt::screen::{Cell, CellContentTag, CellWide, RowSemanticPrompt, Screen};
use libghostty_vt::style::{self, Style, StyleColor};
use libghostty_vt::terminal::CompressionMode;

use crate::failure::Failure;
use crate::shown::{ModeName, Shown, ShownCell, ShownMode};

const MOST_POINTS_OF_THE_REFERENCE: usize = 64;
const RESET_THAT_TURNS_THE_CLEARING_OF_A_PROMPT_ON: &[u8] = b"\x1Bc";
const WIDTH_OF_A_CELL: u32 = 8;
const HEIGHT_OF_A_CELL: u32 = 16;

const PLAIN_MODES: [(u16, Mode); 1] = [(4, Mode::INSERT)];
const PRIVATE_MODES: [(u16, Mode); 15] = [
    (1, Mode::DECCKM),
    (6, Mode::ORIGIN),
    (7, Mode::WRAPAROUND),
    (12, Mode::CURSOR_BLINKING),
    (25, Mode::CURSOR_VISIBLE),
    (66, Mode::KEYPAD_KEYS),
    (1000, Mode::NORMAL_MOUSE),
    (1002, Mode::BUTTON_MOUSE),
    (1003, Mode::ANY_MOUSE),
    (1004, Mode::FOCUS_EVENT),
    (1006, Mode::SGR_MOUSE),
    (1007, Mode::ALT_SCROLL),
    (2004, Mode::BRACKETED_PASTE),
    (2026, Mode::SYNC_OUTPUT),
    (2027, Mode::GRAPHEME_CLUSTER),
];

#[derive(Debug)]
pub struct Reference {
    terminal: libghostty_vt::Terminal<'static>,
    size: Size,
}

impl Reference {
    pub fn new(size: Size) -> Result<Self, Failure> {
        let mut terminal =
            libghostty_vt::Terminal::new(size.columns, size.rows).map_err(Failure::Reference)?;
        terminal
            .set_scrollback_max_bytes(usize::MAX)
            .and_then(|terminal| terminal.set_scrollback_max_lines(None))
            .and_then(|terminal| terminal.enable_default_cursor_blink(false))
            .and_then(|terminal| terminal.set_default_mode(Mode::GRAPHEME_CLUSTER, true))
            .and_then(|terminal| terminal.set_mode(Mode::GRAPHEME_CLUSTER, true))
            .map_err(Failure::Reference)?;
        terminal.vt_write(RESET_THAT_TURNS_THE_CLEARING_OF_A_PROMPT_ON);
        Ok(Self { terminal, size })
    }

    pub fn take(&mut self, bytes: &[u8]) {
        self.terminal.vt_write(bytes);
    }

    pub fn change_the_size(&mut self, size: Size) -> Result<(), Failure> {
        self.terminal
            .resize(size.columns, size.rows, WIDTH_OF_A_CELL, HEIGHT_OF_A_CELL)
            .map_err(Failure::Reference)?;
        self.size = size;
        Ok(())
    }

    pub fn stand_at_the_size(&mut self, size: Size) -> Result<(), Failure> {
        let holds_a_picture = self
            .terminal
            .mode(Mode::SYNC_OUTPUT)
            .map_err(Failure::Reference)?;
        self.change_the_size(size)?;
        self.terminal
            .set_mode(Mode::SYNC_OUTPUT, holds_a_picture)
            .map(drop)
            .map_err(Failure::Reference)
    }

    pub fn is_a_wrap_pending(&self) -> Result<bool, Failure> {
        self.terminal
            .is_cursor_pending_wrap()
            .and_then(|is_pending| Ok(is_pending && self.terminal.mode(Mode::WRAPAROUND)?))
            .map_err(Failure::Reference)
    }

    pub fn failed_at_a_sequence(&self) -> Result<bool, Failure> {
        self.terminal
            .did_vt_processing_error()
            .map_err(Failure::Reference)
    }

    pub fn hides_a_wrap(&self) -> Result<bool, Failure> {
        self.terminal
            .is_cursor_pending_wrap()
            .and_then(|is_pending| Ok(is_pending && !self.terminal.mode(Mode::WRAPAROUND)?))
            .map_err(Failure::Reference)
    }

    pub fn compress_all(&mut self) -> Result<(), Failure> {
        self.terminal
            .compress(CompressionMode::Full)
            .map(drop)
            .map_err(Failure::Reference)
    }

    pub fn count_of_rows_of_the_history(&self) -> Result<usize, Failure> {
        self.terminal.scrollback_rows().map_err(Failure::Reference)
    }

    pub fn ends_with_the_background_of_a_look(&self, row: u16) -> Result<bool, Failure> {
        let column = self.size.columns.saturating_sub(1);
        self.reference_to(Place { row, column })
            .and_then(|place| is_empty_with_the_background_of_a_look(&place))
            .map_err(Failure::Reference)
    }

    pub fn ends_with_a_gap_before_a_wide_character(&self, row: u16) -> Result<bool, Failure> {
        let column = self.size.columns.saturating_sub(1);
        self.reference_to(Place { row, column })
            .and_then(|place| place.cell())
            .and_then(|cell| cell.wide())
            .map(|wide| wide == CellWide::SpacerHead)
            .map_err(Failure::Reference)
    }

    pub fn last_row_of_the_history_ends_with_the_background_of_a_look(
        &self,
    ) -> Result<bool, Failure> {
        match self.place_of_the_end_of_the_history()? {
            Some(place) => self
                .terminal
                .grid_ref(place)
                .and_then(|place| is_empty_with_the_background_of_a_look(&place))
                .map_err(Failure::Reference),
            None => Ok(false),
        }
    }

    pub fn end_of_the_history(&self) -> Result<Option<ShownCell>, Failure> {
        self.place_of_the_end_of_the_history()?
            .map(|place| {
                self.terminal
                    .grid_ref(place)
                    .and_then(|cell| shown_cell_at(&cell))
                    .map_err(Failure::Reference)
            })
            .transpose()
    }

    fn place_of_the_end_of_the_history(&self) -> Result<Option<Point>, Failure> {
        let last_row = self.count_of_rows_of_the_history()?.checked_sub(1);
        Ok(last_row.map(|row| {
            Point::History(Coordinate {
                x: self.size.columns.saturating_sub(1),
                y: u32::try_from(row).unwrap_or(u32::MAX),
            })
        }))
    }

    pub fn row_goes_on(&self, row: u16) -> Result<bool, Failure> {
        self.reference_to(Place { row, column: 0 })
            .and_then(|cell| cell.row())
            .and_then(|row| row.is_wrapped())
            .map_err(Failure::Reference)
    }

    pub fn row_continues_the_one_above(&self, row: u16) -> Result<bool, Failure> {
        self.reference_to(Place { row, column: 0 })
            .and_then(|cell| cell.row())
            .and_then(|row| row.is_wrap_continuation())
            .map_err(Failure::Reference)
    }

    pub fn part_of_a_prompt_in(&self, row: u16) -> Result<RowSemanticPrompt, Failure> {
        self.reference_to(Place { row, column: 0 })
            .and_then(|cell| cell.row())
            .and_then(|row| row.semantic_prompt())
            .map_err(Failure::Reference)
    }

    pub fn last_row_of_the_history_goes_on(&self) -> Result<bool, Failure> {
        match self.count_of_rows_of_the_history()?.checked_sub(1) {
            Some(last) => self.row_of_the_history_goes_on(last),
            None => Ok(false),
        }
    }

    pub fn row_of_the_history_goes_on(&self, row: usize) -> Result<bool, Failure> {
        let place = Coordinate {
            x: 0,
            y: u32::try_from(row).unwrap_or(u32::MAX),
        };
        self.terminal
            .grid_ref(Point::History(place))
            .and_then(|cell| cell.row())
            .and_then(|row| row.is_wrapped())
            .map_err(Failure::Reference)
    }

    pub fn row_of_the_history_is_empty(&self, row: usize) -> Result<bool, Failure> {
        let cells = self.row_of_the_history(row)?;
        Ok(cells.iter().all(|cell| cell.kind == Kind::Empty))
    }

    pub fn row_of_the_history(&self, row: usize) -> Result<Vec<ShownCell>, Failure> {
        let y = u32::try_from(row).unwrap_or(u32::MAX);
        (0..self.size.columns)
            .map(|x| self.terminal.grid_ref(Point::History(Coordinate { x, y })))
            .map(|place| place.and_then(|place| shown_cell_at(&place)))
            .collect::<Result<_, _>>()
            .map_err(Failure::Reference)
    }

    pub fn screen(&self) -> Result<Shown, Failure> {
        self.read_the_screen().map_err(Failure::Reference)
    }

    pub fn cursor(&self) -> Result<Place, Failure> {
        self.place_of_the_cursor().map_err(Failure::Reference)
    }

    fn place_of_the_cursor(&self) -> libghostty_vt::error::Result<Place> {
        Ok(Place {
            row: self.terminal.cursor_y()?,
            column: self.terminal.cursor_x()?,
        })
    }

    pub fn cell_at(&self, place: Place) -> Result<ShownCell, Failure> {
        self.reference_to(place)
            .and_then(|cell| shown_cell_at(&cell))
            .map_err(Failure::Reference)
    }

    fn read_the_screen(&self) -> libghostty_vt::error::Result<Shown> {
        let terminal = &self.terminal;
        Ok(Shown {
            screen: match terminal.active_screen()? {
                Screen::Primary => ScreenInUse::Main,
                Screen::Alternate => ScreenInUse::Alternate,
            },
            cursor: self.place_of_the_cursor()?,
            is_a_wrap_pending: terminal.is_cursor_pending_wrap()?
                && terminal.mode(Mode::WRAPAROUND)?,
            keyboard_flags: terminal.kitty_keyboard_flags()?.bits(),
            modes: self.modes()?,
            rows: (0..self.size.rows)
                .map(|row| self.cells_of(row))
                .collect::<Result<_, _>>()?,
        })
    }

    fn modes(&self) -> libghostty_vt::error::Result<Vec<ShownMode>> {
        let plain = PLAIN_MODES.map(|(number, mode)| (ModeName::Plain(number), mode));
        let private = PRIVATE_MODES.map(|(number, mode)| (ModeName::Private(number), mode));
        plain
            .into_iter()
            .chain(private)
            .map(|(name, mode)| {
                let is_set = self.terminal.mode(mode)?;
                Ok(ShownMode { name, is_set })
            })
            .collect()
    }

    fn cells_of(&self, row: u16) -> libghostty_vt::error::Result<Vec<ShownCell>> {
        (0..self.size.columns)
            .map(|column| self.reference_to(Place { row, column }))
            .map(|cell| cell.and_then(|cell| shown_cell_at(&cell)))
            .collect()
    }

    fn reference_to(&self, place: Place) -> libghostty_vt::error::Result<GridRef<'_>> {
        self.terminal.grid_ref(Point::Active(Coordinate {
            x: place.column,
            y: u32::from(place.row),
        }))
    }
}

fn is_empty_with_the_background_of_a_look(
    place: &GridRef<'_>,
) -> libghostty_vt::error::Result<bool> {
    let cell = place.cell()?;
    let has_a_look_alone = cell.content_tag()? == CellContentTag::Codepoint
        && !cell.has_text()?
        && cell.wide()? != CellWide::SpacerTail;
    Ok(has_a_look_alone && look_of(place.style()?).background != Color::Default)
}

fn shown_cell_at(place: &GridRef<'_>) -> libghostty_vt::error::Result<ShownCell> {
    let cell = place.cell()?;
    let kind = match (cell.wide()?, cell.has_text()?) {
        (CellWide::SpacerTail, _) => Kind::SecondOfTwo,
        (CellWide::SpacerHead, _) | (CellWide::Narrow | CellWide::Wide, false) => Kind::Empty,
        (CellWide::Narrow, true) => Kind::OneCell,
        (CellWide::Wide, true) => Kind::FirstOfTwo,
    };
    let points = match kind {
        Kind::Empty | Kind::SecondOfTwo => Vec::new(),
        Kind::OneCell | Kind::FirstOfTwo => points_at(place)?,
    };
    Ok(ShownCell {
        kind,
        points,
        look: look_at(place, cell)?,
    })
}

fn points_at(place: &GridRef<'_>) -> libghostty_vt::error::Result<Vec<char>> {
    let mut points = ['\0'; MOST_POINTS_OF_THE_REFERENCE];
    let count = place.graphemes(&mut points)?;
    Ok(points.into_iter().take(count).collect())
}

fn look_at(place: &GridRef<'_>, cell: Cell) -> libghostty_vt::error::Result<Look> {
    let mut look = look_of(place.style()?);
    look.background = match cell.content_tag()? {
        CellContentTag::Codepoint | CellContentTag::CodepointGrapheme => look.background,
        CellContentTag::BgColorPalette => Color::OfThePalette(cell.bg_color_palette()?.0),
        CellContentTag::BgColorRgb => {
            let color = cell.bg_rgb_color()?;
            Color::Direct {
                red: color.r,
                green: color.g,
                blue: color.b,
            }
        }
    };
    Ok(look)
}

fn look_of(style: Style) -> Look {
    let attributes = [
        (Attribute::Bold, style.bold),
        (Attribute::Faint, style.faint),
        (Attribute::Italic, style.italic),
        (Attribute::Blinking, style.blink),
        (Attribute::Reversed, style.inverse),
        (Attribute::Hidden, style.invisible),
        (Attribute::StruckOut, style.strikethrough),
        (Attribute::Overlined, style.overline),
    ];
    let mut look = Look::default();
    for (attribute, is_set) in attributes {
        if is_set {
            look = look.with(attribute);
        }
    }
    look.underline = underline_of(style.underline);
    look.text = color_of(style.fg_color);
    look.background = color_of(style.bg_color);
    look.color_of_the_underline = color_of(style.underline_color);
    look
}

fn underline_of(underline: style::Underline) -> Underline {
    match underline {
        style::Underline::Single => Underline::Straight,
        style::Underline::Double => Underline::Double,
        style::Underline::Curly => Underline::Curly,
        style::Underline::Dotted => Underline::Dotted,
        style::Underline::Dashed => Underline::Dashed,
        style::Underline::None | _ => Underline::None,
    }
}

fn color_of(color: StyleColor) -> Color {
    match color {
        StyleColor::None => Color::Default,
        StyleColor::Palette(number) => Color::OfThePalette(number.0),
        StyleColor::Rgb(color) => Color::Direct {
            red: color.r,
            green: color.g,
            blue: color.b,
        },
    }
}
