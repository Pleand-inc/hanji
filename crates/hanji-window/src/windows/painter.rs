mod field;

use std::collections::HashMap;
use std::slice::Iter;

use hanji_configuration::pipe::picture::{
    CursorForm, Item, LineKind, Picture, TextAlign, TextLook,
};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use windows_canvas::{
    Brush, ColorF, DrawingSession, Matrix3x2, Rect, Result, RoundedRect, Vector2,
};
use windows_text::{TextAlignment, TextFormat, TextLayout, Trimming};

use super::faces::{Faces, Lettering};
use crate::cell::Fitting;
use crate::lines::turning::TurningArc;
use crate::lines::{CellLines, POINTS_OF_A_THIN_CURSOR, middle_of_the_edge};
use crate::scale::{area_on_whole_pixels, point_on_a_whole_pixel, whole_pixels_of};
use field::draw_a_field;

const MOST_KEPT_TEXTS: usize = 10_000;
const WIDER_THAN_ANY_CELL: f32 = 10_000.0;
const PART_OF_A_CELL_THAT_A_THIN_CURSOR_TAKES: f32 = 0.25;

#[derive(PartialEq, Eq, Hash)]
struct CellText {
    text: String,
    is_bold: bool,
    is_italic: bool,
    cells: u8,
}

struct LaidText {
    layout: TextLayout,
    fitting: Fitting,
}

pub struct Painter {
    pub faces: Faces,
    pub place_of_the_input: Option<Area>,
    kept: HashMap<CellText, LaidText>,
}

#[must_use]
pub fn drawn(color: Color) -> ColorF {
    ColorF::from_rgba8(color.red, color.green, color.blue, color.alpha)
}

fn box_of(area: Area) -> Rect {
    Rect::from_xywh(area.x, area.y, area.width, area.height)
}

fn placed(area: Area, scale: f32) -> Rect {
    box_of(area_on_whole_pixels(area, scale))
}

fn placed_in_pixels(area: Area) -> Rect {
    placed(area, 1.0)
}

fn vector(point: Point) -> Vector2 {
    Vector2::new(point.x, point.y)
}

fn draw_an_edge(
    (area, radius): (Area, f32),
    thickness: f32,
    (session, brush): (&DrawingSession<'_>, &Brush),
) {
    let Some(middle) = middle_of_the_edge(area, thickness).map(box_of) else {
        return;
    };
    if radius > 0.0 {
        let radius_of_the_middle = (radius - thickness / 2.0).max(0.0);
        let rounded = RoundedRect::uniform(middle, radius_of_the_middle);
        session.draw_rounded_rect(&rounded, brush, thickness);
    } else {
        session.draw_rect(&middle, brush, thickness);
    }
}

fn draw_a_turning_sign(arc: &TurningArc, (session, brush): (&DrawingSession<'_>, &Brush)) {
    for (start, end) in &arc.overlapping_strokes {
        session.draw_line(vector(*start), vector(*end), brush, arc.thickness);
    }
}

fn laid_in(
    room: Area,
    (text, look, align): (&str, TextLook, TextAlign),
    faces: &Faces,
) -> TextLayout {
    let format = faces.format_of_a_label(look);
    let laid = |format: &TextFormat| {
        faces.laid(
            (text, Lettering::of(look)),
            (format, room.width, room.height),
        )
    };
    let wanted = match align {
        TextAlign::Start => None,
        TextAlign::Center => Some(TextAlignment::Center),
        TextAlign::End => Some(TextAlignment::Trailing),
    };
    let fits = |_: &TextAlignment| {
        let whole = laid(&format.clone().with_trimming(Trimming::None));
        whole.metrics().width_including_trailing_whitespace <= room.width
    };
    match wanted.filter(fits) {
        Some(alignment) => laid(&format.clone().with_alignment(alignment)),
        None => laid(&format),
    }
}

fn inside(area: Area, corner: Point) -> Area {
    Area {
        x: corner.x + area.x,
        y: corner.y + area.y,
        ..area
    }
}

impl Painter {
    #[must_use]
    pub fn with(faces: Faces) -> Self {
        Self {
            faces,
            place_of_the_input: None,
            kept: HashMap::new(),
        }
    }

    pub fn draw(&mut self, picture: &Picture, session: &DrawingSession<'_>) -> Result<()> {
        if self.kept.len() > MOST_KEPT_TEXTS {
            self.kept.clear();
        }
        let base = drawn(picture.base);
        session.clear(base);
        let brush = session.create_solid_brush(base)?;
        self.place_of_the_input = None;
        self.draw_until_the_clip_ends(&mut picture.items.iter(), (session, &brush));
        Ok(())
    }

    fn draw_until_the_clip_ends(
        &mut self,
        items: &mut Iter<'_, Item>,
        (session, brush): (&DrawingSession<'_>, &Brush),
    ) {
        while let Some(item) = items.next() {
            match item {
                Item::Clip(area) => session.with_clip(&placed(*area, self.faces.scale), || {
                    self.draw_until_the_clip_ends(items, (session, brush));
                }),
                Item::EndOfTheClip => return,
                Item::Fill { color, .. }
                | Item::Outline { color, .. }
                | Item::Cells { color, .. }
                | Item::Line { color, .. }
                | Item::Label { color, .. }
                | Item::TurningSign { color, .. }
                | Item::Cursor { color, .. } => {
                    brush.set_color(drawn(*color));
                    self.draw_in_one_color(item, (session, brush));
                }
                Item::Field(field) => {
                    let place = draw_a_field(field, &self.faces, (session, brush));
                    self.place_of_the_input = Some(place);
                }
                Item::PlaceOfTheInput(area) => {
                    let place = area_on_whole_pixels(*area, self.faces.scale);
                    self.place_of_the_input = Some(place);
                }
            }
        }
    }

    fn draw_in_one_color(&mut self, item: &Item, (session, brush): (&DrawingSession<'_>, &Brush)) {
        let scale = self.faces.scale;
        match item {
            Item::Fill { area, radius, .. } => {
                let box_of_the_fill = placed(*area, scale);
                if *radius > 0.0 {
                    let rounded = RoundedRect::uniform(box_of_the_fill, *radius * scale);
                    session.fill_rounded_rect(&rounded, brush);
                } else {
                    session.fill_rect(&box_of_the_fill, brush);
                }
            }
            Item::Outline {
                area,
                radius,
                thickness,
                ..
            } => {
                let shape = (area_on_whole_pixels(*area, scale), *radius * scale);
                draw_an_edge(shape, whole_pixels_of(*thickness, scale), (session, brush));
            }
            Item::Cells {
                point,
                is_bold,
                is_italic,
                clusters,
                ..
            } => {
                let corner = point_on_a_whole_pixel(*point, scale);
                for ((column, cells), text) in clusters.each() {
                    let place = Point {
                        x: corner.x + f32::from(column) * f32::from(self.faces.cell.width),
                        ..corner
                    };
                    let text = CellText {
                        text: text.to_owned(),
                        is_bold: *is_bold,
                        is_italic: *is_italic,
                        cells,
                    };
                    self.draw_a_text((text, place), (session, brush));
                }
            }
            Item::Line {
                point, cells, kind, ..
            } => {
                let corner = point_on_a_whole_pixel(*point, scale);
                self.draw_a_line((corner, *cells, *kind), (session, brush));
            }
            Item::Label {
                area,
                look,
                align,
                text,
                ..
            } => {
                let room = area_on_whole_pixels(*area, scale);
                let laid = laid_in(room, (text, *look, *align), &self.faces);
                session.draw_text_layout(Vector2::new(room.x, room.y), &laid, brush);
            }
            Item::Cursor {
                point, cells, form, ..
            } => {
                let corner = point_on_a_whole_pixel(*point, scale);
                self.draw_a_cursor((corner, *cells, *form), (session, brush));
            }
            Item::TurningSign { area, step, .. } => {
                let arc = TurningArc::of(area_on_whole_pixels(*area, scale), *step);
                draw_a_turning_sign(&arc, (session, brush));
            }
            Item::Field(_) | Item::Clip(_) | Item::EndOfTheClip | Item::PlaceOfTheInput(_) => {}
        }
    }

    fn draw_a_text(
        &mut self,
        (text, place): (CellText, Point),
        (session, brush): (&DrawingSession<'_>, &Brush),
    ) {
        let baseline = f32::from(self.faces.cell.baseline);
        let faces = &self.faces;
        let laid = self
            .kept
            .entry(text)
            .or_insert_with_key(|text| laid(text, faces));
        let Fitting {
            scaling,
            offset,
            lowering,
        } = laid.fitting;
        let corner = Vector2::new(place.x + offset, place.y + lowering);
        if laid.fitting == Fitting::AS_IT_IS {
            session.draw_text_layout(corner, &laid.layout, brush);
        } else {
            let start_of_the_letters = Vector2::new(corner.x, corner.y + baseline);
            let scaled = Matrix3x2::scale_around(scaling, scaling, start_of_the_letters);
            session.with_transform(&scaled, || {
                session.draw_text_layout(corner, &laid.layout, brush);
            });
        }
    }

    fn draw_a_line(
        &self,
        (corner, cells, kind): (Point, u16, LineKind),
        (session, brush): (&DrawingSession<'_>, &Brush),
    ) {
        let lines = CellLines::of(self.faces.cell);
        for area in lines.areas(kind, cells) {
            session.fill_rect(&placed_in_pixels(inside(area, corner)), brush);
        }
        if kind == LineKind::Curly {
            let wave: Vec<Vector2> = lines
                .wave(cells)
                .into_iter()
                .map(|part| Vector2::new(corner.x + part.x, corner.y + part.y))
                .collect();
            let whole = Area {
                x: corner.x,
                y: corner.y,
                width: f32::from(cells) * f32::from(self.faces.cell.width),
                height: f32::from(self.faces.cell.height),
            };
            session.with_clip(&placed_in_pixels(whole), || {
                for (start, end) in wave.iter().zip(wave.iter().skip(1)) {
                    session.draw_line(*start, *end, brush, f32::from(lines.thickness));
                }
            });
        }
    }

    fn draw_a_cursor(
        &self,
        (corner, cells, form): (Point, u8, CursorForm),
        (session, brush): (&DrawingSession<'_>, &Brush),
    ) {
        let height = f32::from(self.faces.cell.height);
        let thin = (height * PART_OF_A_CELL_THAT_A_THIN_CURSOR_TAKES)
            .min(whole_pixels_of(POINTS_OF_A_THIN_CURSOR, self.faces.scale))
            .max(1.0);
        let whole = Area {
            x: corner.x,
            y: corner.y,
            width: f32::from(cells) * f32::from(self.faces.cell.width),
            height,
        };
        match form {
            CursorForm::Block => session.fill_rect(&placed_in_pixels(whole), brush),
            CursorForm::Bar => {
                let bar = Area {
                    width: thin,
                    ..whole
                };
                session.fill_rect(&placed_in_pixels(bar), brush);
            }
            CursorForm::Underline => {
                let line = Area {
                    y: whole.y + height - thin,
                    height: thin,
                    ..whole
                };
                session.fill_rect(&placed_in_pixels(line), brush);
            }
            CursorForm::Outline => {
                let thickness = (thin / 2.0).round().max(1.0);
                draw_an_edge((whole, 0.0), thickness, (session, brush));
            }
        }
    }
}

fn laid(text: &CellText, faces: &Faces) -> LaidText {
    let format = faces.format_of_the_cells(text.is_bold, text.is_italic);
    let height = f32::from(faces.cell.height);
    let layout = faces.laid(
        (&text.text, Lettering::OfTheTerminal),
        (&format, WIDER_THAN_ANY_CELL, height),
    );
    let width = layout.metrics().width_including_trailing_whitespace;
    LaidText {
        layout,
        fitting: faces
            .cell
            .fitting((width, text.cells), faces.size_in_pixels()),
    }
}
