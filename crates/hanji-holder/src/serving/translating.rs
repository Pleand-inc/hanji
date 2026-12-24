use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use hanji_engine::terminal as engine;
use hanji_engine::terminal::{KeyForm, Kind, ModifyOtherKeys, MouseForm, ReadScreen, Terminal};
use hanji_protocol::look::{Attribute, Attributes, Color, Look, Underline};
use hanji_protocol::numbers::{LinkNumber, Size};
use hanji_protocol::row::{Cell, FurtherPoints, Link, Row, Style};
use hanji_protocol::screen::{
    Cursor, CursorShape, Mode, Modes, MouseReports, ScreenInUse, SetModes,
};
use hanji_protocol::terminal::{BlockedBy, Status, StatusRecord};
use hanji_protocol::viewer::{Colours, Rgb};

const ATTRIBUTES: [(engine::Attribute, Attribute); 8] = [
    (engine::Attribute::Bold, Attribute::Bold),
    (engine::Attribute::Faint, Attribute::Faint),
    (engine::Attribute::Italic, Attribute::Italic),
    (engine::Attribute::Blinking, Attribute::Blinking),
    (engine::Attribute::Reversed, Attribute::Reversed),
    (engine::Attribute::Hidden, Attribute::Hidden),
    (engine::Attribute::StruckOut, Attribute::StruckOut),
    (engine::Attribute::Overlined, Attribute::Overlined),
];

pub fn size_of(size: engine::Size) -> Size {
    Size {
        columns: size.columns,
        rows: size.rows,
    }
}

pub fn colors_of(colours: Colours) -> engine::ViewerColors {
    let color_of = |color: Rgb| engine::Rgb {
        red: color.red,
        green: color.green,
        blue: color.blue,
    };
    engine::ViewerColors {
        text: Some(color_of(colours.text)),
        background: Some(color_of(colours.background)),
    }
}

fn color_of(color: engine::Color) -> Color {
    match color {
        engine::Color::Default => Color::Default,
        engine::Color::OfThePalette(place) => Color::OfThePalette(place),
        engine::Color::Direct { red, green, blue } => Color::Direct { red, green, blue },
    }
}

fn underline_of(underline: engine::Underline) -> Underline {
    match underline {
        engine::Underline::None => Underline::None,
        engine::Underline::Straight => Underline::Straight,
        engine::Underline::Double => Underline::Double,
        engine::Underline::Curly => Underline::Curly,
        engine::Underline::Dotted => Underline::Dotted,
        engine::Underline::Dashed => Underline::Dashed,
    }
}

fn look_of(look: engine::Look) -> Look {
    Look {
        attributes: ATTRIBUTES
            .into_iter()
            .filter(|(own, _)| look.has(*own))
            .fold(Attributes::default(), |attributes, (_, attribute)| {
                attributes.with(attribute)
            }),
        underline: underline_of(look.underline),
        text: color_of(look.text),
        background: color_of(look.background),
        color_of_the_underline: color_of(look.color_of_the_underline),
    }
}

fn number_of(link: engine::LinkNumber) -> LinkNumber {
    LinkNumber(BuildHasherDefault::<DefaultHasher>::default().hash_one(link))
}

fn cell_of(cell: engine::Cell) -> Cell {
    match (cell.kind(), cell.character()) {
        (Kind::OneCell, Some(character)) => Cell::OneCell(character),
        (Kind::FirstOfTwo, Some(character)) => Cell::FirstOfTwo(character),
        (Kind::SecondOfTwo, _) => Cell::SecondOfTwo,
        (Kind::Empty | Kind::OneCell | Kind::FirstOfTwo, _) => Cell::Empty,
    }
}

pub fn row_of(terminal: &Terminal, read: &engine::Row) -> Row {
    let mut row = Row {
        ends_softly: read.ends_softly(),
        ..Row::default()
    };
    for (column, cell) in (0..).zip(read.cells()) {
        let link = read.link_at(column).and_then(|link| {
            terminal
                .address_of_the_link(link)
                .map(|address| (number_of(link), address))
        });
        if let Some((number, address)) = link
            && row.address_of(number).is_none()
        {
            row.links.push(Link {
                number,
                address: address.to_owned(),
            });
        }
        let style = Style {
            look: look_of(terminal.look(cell.look())),
            link: link.map(|(number, _)| number),
        };
        row.add(cell_of(*cell), style);
        if cell.further_points() > 0 {
            row.further_points.push(FurtherPoints {
                column,
                points: read
                    .points_at(column)
                    .as_slice()
                    .iter()
                    .skip(1)
                    .copied()
                    .collect(),
            });
        }
    }
    row
}

pub fn screen_in_use(read: &ReadScreen) -> ScreenInUse {
    read.number_of_the_oldest_row
        .zip(read.number_of_the_first_row)
        .map_or(ScreenInUse::Alternate, |(oldest, first)| {
            ScreenInUse::Main {
                number_of_the_oldest_row: oldest,
                number_of_the_first_row: first,
            }
        })
}

pub fn cursor_of(read: &ReadScreen) -> Cursor {
    let look = read.cursor_look;
    let shape = match look.shape {
        engine::CursorShape::DefaultOfTheViewer => CursorShape::OfTheViewer,
        engine::CursorShape::Block => CursorShape::Block,
        engine::CursorShape::Underline => CursorShape::Underline,
        engine::CursorShape::Bar => CursorShape::Bar,
    };
    Cursor {
        row: read.cursor.row,
        column: read.cursor.column,
        is_shown: look.is_shown,
        shape,
        blinks: (shape != CursorShape::OfTheViewer || look.blinks).then_some(look.blinks),
    }
}

pub fn modes_of(read: &ReadScreen) -> Modes {
    let modes = read.input_modes;
    let set = [
        (
            Mode::CursorKeysInTheApplicationForm,
            modes.cursor_keys == KeyForm::Application,
        ),
        (
            Mode::KeypadInTheApplicationForm,
            modes.keypad == KeyForm::Application,
        ),
        (Mode::MouseInTheSgrForm, modes.mouse_form == MouseForm::Sgr),
        (Mode::WheelSendsCursorKeys, modes.wheel_sends_cursor_keys),
        (Mode::FocusIsReported, modes.focus_is_reported),
        (Mode::PasteIsMarked, modes.paste_is_marked),
    ]
    .into_iter()
    .filter(|(_, is_set)| *is_set)
    .fold(SetModes::default(), |set, (mode, _)| set.with(mode));
    Modes {
        set,
        mouse: match modes.mouse {
            engine::MouseReports::None => MouseReports::None,
            engine::MouseReports::Presses => MouseReports::Presses,
            engine::MouseReports::PressesAndDrags => MouseReports::Drags,
            engine::MouseReports::AllMotion => MouseReports::AllMotion,
        },
        level_of_modify_other_keys: match modes.modify_other_keys {
            ModifyOtherKeys::Level0 => 0,
            ModifyOtherKeys::Level2 => 2,
        },
        keyboard_flags: read.keyboard_flags,
    }
}

pub fn record_of(record: &engine::StatusRecord) -> StatusRecord {
    StatusRecord {
        id: record.id().map(str::to_owned),
        status: match record.status() {
            engine::Status::Idle => Status::Idle,
            engine::Status::Working => Status::Working,
            engine::Status::Done => Status::Done,
            engine::Status::Blocked => Status::Blocked,
            engine::Status::Error => Status::Error,
        },
        kind: record.blocked_on().map(|kind| match kind {
            engine::BlockedOn::Permission => BlockedBy::Permission,
            engine::BlockedOn::Question => BlockedBy::Question,
            engine::BlockedOn::Auth => BlockedBy::Auth,
        }),
        progress: record.progress(),
        app: record.app().map(str::to_owned),
        title: record.title().map(str::to_owned),
        message: record.message().map(str::to_owned),
        count_at_the_last_report: record.count_at_the_last_report(),
        count_at_the_present_status: record.count_at_the_present_status(),
    }
}
