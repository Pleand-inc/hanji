use hanji_configuration::pipe::fault::Fault;
use hanji_configuration::pipe::fields::{
    byte, flag, length, number_of_2_bytes, number_of_4_bytes, point, short_text, size, text,
};
use hanji_configuration::pipe::picture::{
    Clusters, CursorForm, Field, Item, LineKind, Picture, TextAlign, TextLook,
};
use hanji_configuration::pipe::shape::{Area, Color};

use super::Misread;

pub fn picture(rest: &mut &[u8]) -> Result<Picture, Misread> {
    let size = size(rest)?;
    let base = color(rest)?;
    let count = number_of_4_bytes(rest)?;
    let mut items = Vec::new();
    let mut open_clips = 0_u32;
    for _ in 0..count {
        let item = item(rest)?;
        if matches!(item, Item::Clip(_)) {
            open_clips += 1;
        }
        if item == Item::EndOfTheClip {
            open_clips = open_clips.checked_sub(1).ok_or(Misread::Clips)?;
        }
        items.push(item);
    }
    if open_clips == 0 {
        Ok(Picture { size, base, items })
    } else {
        Err(Misread::Clips)
    }
}

fn item(rest: &mut &[u8]) -> Result<Item, Fault> {
    match byte(rest)? {
        1 => Ok(Item::Fill {
            area: area(rest)?,
            radius: length(rest)?,
            color: color(rest)?,
        }),
        2 => Ok(Item::Outline {
            area: area(rest)?,
            radius: length(rest)?,
            color: color(rest)?,
            thickness: length(rest)?,
        }),
        3 => Ok(Item::Cells {
            point: point(rest)?,
            is_bold: flag(rest)?,
            is_italic: flag(rest)?,
            color: color(rest)?,
            clusters: clusters(rest)?,
        }),
        4 => Ok(Item::Line {
            point: point(rest)?,
            cells: number_of_2_bytes(rest)?,
            kind: line_kind(rest)?,
            color: color(rest)?,
        }),
        5 => Ok(Item::Label {
            area: area(rest)?,
            look: look(rest)?,
            align: text_align(rest)?,
            color: color(rest)?,
            text: text(rest)?,
        }),
        6 => field(rest).map(Item::Field),
        7 => Ok(Item::TurningSign {
            area: area(rest)?,
            step: byte(rest)?,
            color: color(rest)?,
        }),
        8 => Ok(Item::Cursor {
            point: point(rest)?,
            cells: byte(rest)?,
            form: cursor_form(rest)?,
            color: color(rest)?,
        }),
        9 => area(rest).map(Item::Clip),
        10 => Ok(Item::EndOfTheClip),
        11 => area(rest).map(Item::PlaceOfTheInput),
        other => Err(Fault::UnknownKind(other)),
    }
}

pub fn area(rest: &mut &[u8]) -> Result<Area, Fault> {
    Ok(Area {
        x: length(rest)?,
        y: length(rest)?,
        width: length(rest)?,
        height: length(rest)?,
    })
}

pub fn clusters(rest: &mut &[u8]) -> Result<Clusters, Fault> {
    let mut clusters = Clusters::default();
    for _ in 0..number_of_2_bytes(rest)? {
        let place = (number_of_2_bytes(rest)?, byte(rest)?);
        clusters.push(place, &short_text(rest)?);
    }
    Ok(clusters)
}

fn color(rest: &mut &[u8]) -> Result<Color, Fault> {
    Ok(Color {
        red: byte(rest)?,
        green: byte(rest)?,
        blue: byte(rest)?,
        alpha: byte(rest)?,
    })
}

fn line_kind(rest: &mut &[u8]) -> Result<LineKind, Fault> {
    match byte(rest)? {
        1 => Ok(LineKind::Straight),
        2 => Ok(LineKind::Double),
        3 => Ok(LineKind::Curly),
        4 => Ok(LineKind::Dotted),
        5 => Ok(LineKind::Dashed),
        6 => Ok(LineKind::ThroughTheLetters),
        7 => Ok(LineKind::AboveTheLetters),
        other => Err(Fault::NotAValue(other)),
    }
}

fn cursor_form(rest: &mut &[u8]) -> Result<CursorForm, Fault> {
    match byte(rest)? {
        1 => Ok(CursorForm::Block),
        2 => Ok(CursorForm::Bar),
        3 => Ok(CursorForm::Underline),
        4 => Ok(CursorForm::Outline),
        other => Err(Fault::NotAValue(other)),
    }
}

fn look(rest: &mut &[u8]) -> Result<TextLook, Fault> {
    Ok(TextLook {
        is_in_the_font_of_the_terminal: flag(rest)?,
        is_bold: flag(rest)?,
        size: length(rest)?,
    })
}

fn text_align(rest: &mut &[u8]) -> Result<TextAlign, Fault> {
    match byte(rest)? {
        1 => Ok(TextAlign::Start),
        2 => Ok(TextAlign::Center),
        3 => Ok(TextAlign::End),
        other => Err(Fault::NotAValue(other)),
    }
}

fn field(rest: &mut &[u8]) -> Result<Field, Fault> {
    Ok(Field {
        area: area(rest)?,
        look: look(rest)?,
        color: color(rest)?,
        color_of_the_cursor: color(rest)?,
        color_of_the_selection: color(rest)?,
        has_the_cursor_before_the_selection: flag(rest)?,
        before: text(rest)?,
        selected: text(rest)?,
        composition: text(rest)?,
        after: text(rest)?,
    })
}
