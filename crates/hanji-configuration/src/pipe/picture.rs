use crate::pipe::fault::NotWritten;
use crate::pipe::shape::{Area, Color, Point, Size};
use crate::pipe::writer::Writer;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Cluster {
    column: u16,
    cells: u8,
    end_of_the_text: usize,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Clusters {
    text: String,
    clusters: Vec<Cluster>,
}

impl Clusters {
    pub fn push(&mut self, (column, cells): (u16, u8), text: &str) {
        self.text.push_str(text);
        self.clusters.push(Cluster {
            column,
            cells,
            end_of_the_text: self.text.len(),
        });
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.clusters.is_empty()
    }

    pub fn each(&self) -> impl Iterator<Item = ((u16, u8), &str)> {
        self.clusters.iter().scan(0, |start, cluster| {
            let text = self.text.get(*start..cluster.end_of_the_text);
            *start = cluster.end_of_the_text;
            Some(((cluster.column, cluster.cells), text.unwrap_or_default()))
        })
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.count(self.clusters.len())?;
        for ((column, cells), text) in self.each() {
            writer.number_of_2_bytes(column);
            writer.byte(cells);
            writer.short_text(text)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LineKind {
    Straight,
    Double,
    Curly,
    Dotted,
    Dashed,
    ThroughTheLetters,
    AboveTheLetters,
}

impl LineKind {
    fn number(self) -> u8 {
        match self {
            Self::Straight => 1,
            Self::Double => 2,
            Self::Curly => 3,
            Self::Dotted => 4,
            Self::Dashed => 5,
            Self::ThroughTheLetters => 6,
            Self::AboveTheLetters => 7,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CursorForm {
    Block,
    Bar,
    Underline,
    Outline,
}

impl CursorForm {
    fn number(self) -> u8 {
        match self {
            Self::Block => 1,
            Self::Bar => 2,
            Self::Underline => 3,
            Self::Outline => 4,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TextLook {
    pub is_in_the_font_of_the_terminal: bool,
    pub is_bold: bool,
    pub size: f32,
}

impl TextLook {
    fn write(self, writer: &mut Writer) {
        writer.flag(self.is_in_the_font_of_the_terminal);
        writer.flag(self.is_bold);
        writer.length(self.size);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextAlign {
    Start,
    Center,
    End,
}

impl TextAlign {
    fn number(self) -> u8 {
        match self {
            Self::Start => 1,
            Self::Center => 2,
            Self::End => 3,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Field {
    pub area: Area,
    pub look: TextLook,
    pub color: Color,
    pub color_of_the_cursor: Color,
    pub color_of_the_selection: Color,
    pub has_the_cursor_before_the_selection: bool,
    pub before: String,
    pub selected: String,
    pub composition: String,
    pub after: String,
}

impl Field {
    #[must_use]
    pub fn holds_nothing(&self) -> bool {
        [&self.before, &self.selected, &self.composition, &self.after]
            .into_iter()
            .all(String::is_empty)
    }

    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.area(self.area);
        self.look.write(writer);
        writer.color(self.color);
        writer.color(self.color_of_the_cursor);
        writer.color(self.color_of_the_selection);
        writer.flag(self.has_the_cursor_before_the_selection);
        writer.text(&self.before)?;
        writer.text(&self.selected)?;
        writer.text(&self.composition)?;
        writer.text(&self.after)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Item {
    Fill {
        area: Area,
        radius: f32,
        color: Color,
    },
    Outline {
        area: Area,
        radius: f32,
        color: Color,
        thickness: f32,
    },
    Cells {
        point: Point,
        is_bold: bool,
        is_italic: bool,
        color: Color,
        clusters: Clusters,
    },
    Line {
        point: Point,
        cells: u16,
        kind: LineKind,
        color: Color,
    },
    Label {
        area: Area,
        look: TextLook,
        align: TextAlign,
        color: Color,
        text: String,
    },
    Field(Field),
    TurningSign {
        area: Area,
        step: u8,
        color: Color,
    },
    Cursor {
        point: Point,
        cells: u8,
        form: CursorForm,
        color: Color,
    },
    Clip(Area),
    EndOfTheClip,
    PlaceOfTheInput(Area),
}

impl Item {
    fn kind(&self) -> u8 {
        match self {
            Self::Fill { .. } => 1,
            Self::Outline { .. } => 2,
            Self::Cells { .. } => 3,
            Self::Line { .. } => 4,
            Self::Label { .. } => 5,
            Self::Field(_) => 6,
            Self::TurningSign { .. } => 7,
            Self::Cursor { .. } => 8,
            Self::Clip(_) => 9,
            Self::EndOfTheClip => 10,
            Self::PlaceOfTheInput(_) => 11,
        }
    }

    fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.byte(self.kind());
        match self {
            Self::Fill {
                area,
                radius,
                color,
            } => {
                writer.area(*area);
                writer.length(*radius);
                writer.color(*color);
            }
            Self::Outline {
                area,
                radius,
                color,
                thickness,
            } => {
                writer.area(*area);
                writer.length(*radius);
                writer.color(*color);
                writer.length(*thickness);
            }
            Self::Cells {
                point,
                is_bold,
                is_italic,
                color,
                clusters,
            } => {
                writer.point(*point);
                writer.flag(*is_bold);
                writer.flag(*is_italic);
                writer.color(*color);
                clusters.write(writer)?;
            }
            Self::Line {
                point,
                cells,
                kind,
                color,
            } => {
                writer.point(*point);
                writer.number_of_2_bytes(*cells);
                writer.byte(kind.number());
                writer.color(*color);
            }
            Self::Label {
                area,
                look,
                align,
                color,
                text,
            } => {
                writer.area(*area);
                look.write(writer);
                writer.byte(align.number());
                writer.color(*color);
                writer.text(text)?;
            }
            Self::Field(field) => field.write(writer)?,
            Self::TurningSign { area, step, color } => {
                writer.area(*area);
                writer.byte(*step);
                writer.color(*color);
            }
            Self::Cursor {
                point,
                cells,
                form,
                color,
            } => {
                writer.point(*point);
                writer.byte(*cells);
                writer.byte(form.number());
                writer.color(*color);
            }
            Self::Clip(area) | Self::PlaceOfTheInput(area) => writer.area(*area),
            Self::EndOfTheClip => {}
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Picture {
    pub size: Size,
    pub base: Color,
    pub items: Vec<Item>,
}

impl Picture {
    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        let Ok(count) = u32::try_from(self.items.len()) else {
            return Err(NotWritten::TooManyEntries(self.items.len()));
        };
        writer.size(self.size);
        writer.color(self.base);
        writer.number_of_4_bytes(count);
        self.items.iter().try_for_each(|item| item.write(writer))
    }
}
