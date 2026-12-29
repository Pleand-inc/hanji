use std::ops::Range;

use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::{Clusters, Item, LineKind};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_configuration::terminal::look::{Attribute, ColorOfACell, Look, Underline};

use crate::drawing::grid::Grid;
use crate::drawing::runs::Runs;
use crate::drawing::screen::{Kind, Row};

pub const BLANK: &str = " ";
const NAMED_COLORS_WITH_A_BRIGHT_ONE: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ColorsOfACell {
    pub text: Rgb,
    pub background: Option<Rgb>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Ink {
    is_bold: bool,
    is_italic: bool,
    color: Rgb,
}

#[derive(Clone, Debug)]
pub struct Stretch {
    pub row: u16,
    pub columns: Range<u16>,
    pub selected: Range<u16>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Layers {
    pub fills: Vec<Item>,
    pub letters: Vec<Item>,
    pub lines: Vec<Item>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Painter {
    pub grid: Grid,
    pub origin: Point,
    pub colors: Colors,
    pub bold_is_bright: bool,
    pub is_faint: bool,
}

impl Painter {
    fn color_of_the_text(&self, look: Look) -> Rgb {
        let is_bold = look.has(Attribute::Bold);
        let color = match look.text {
            ColorOfACell::OfThePalette(number)
                if is_bold && self.bold_is_bright && number < NAMED_COLORS_WITH_A_BRIGHT_ONE =>
            {
                ColorOfACell::OfThePalette(number + NAMED_COLORS_WITH_A_BRIGHT_ONE)
            }
            ColorOfACell::Default | ColorOfACell::OfThePalette(_) | ColorOfACell::Direct { .. } => {
                look.text
            }
        };
        let of_bold_text = self.colors.bold.filter(|_| is_bold);
        self.colors
            .of(color)
            .or(of_bold_text)
            .unwrap_or(self.colors.text)
    }

    #[must_use]
    pub fn colors_of(&self, look: Look, is_selected: bool) -> ColorsOfACell {
        let text = self.color_of_the_text(look);
        let background = self.colors.of(look.background);
        let (text, background) = if look.has(Attribute::Reversed) {
            (background.unwrap_or(self.colors.background), Some(text))
        } else {
            (text, background)
        };
        let (text, background) = if is_selected {
            (
                self.colors.selection_text.unwrap_or(text),
                Some(self.colors.selection),
            )
        } else {
            (text, background)
        };
        let text = if look.has(Attribute::Faint) {
            text.halfway_to(background.unwrap_or(self.colors.background))
        } else {
            text
        };
        ColorsOfACell {
            text: self.paled(text),
            background: background.map(|color| self.paled(color)),
        }
    }

    fn paled(&self, color: Rgb) -> Rgb {
        if self.is_faint {
            color.halfway_to(self.colors.background)
        } else {
            color
        }
    }

    #[must_use]
    pub fn paint(&self, row: &Row, stretch: &Stretch) -> Layers {
        let mut fills = Runs::new();
        let mut lines = [Runs::new(), Runs::new(), Runs::new()];
        let mut letters: Vec<(Ink, Clusters)> = Vec::new();
        for column in stretch.columns.clone() {
            let Some((cell, text)) = row.cell(column) else {
                break;
            };
            let cells = match cell.kind {
                Kind::SecondOfTwo => continue,
                Kind::Empty | Kind::OneCell => 1,
                Kind::FirstOfTwo => 2,
            };
            let columns = column..column + u16::from(cells);
            let is_selected = stretch.selected.contains(&column);
            let colors = self.colors_of(cell.look, is_selected);
            if let Some(background) = colors.background {
                fills.add(background, columns.clone());
            }
            for (runs, line) in lines.iter_mut().zip(self.lines_of(cell.look, colors.text)) {
                if let Some(line) = line {
                    runs.add(line, columns.clone());
                }
            }
            if !text.is_empty() && text != BLANK && !cell.look.has(Attribute::Hidden) {
                let ink = Ink {
                    is_bold: cell.look.has(Attribute::Bold),
                    is_italic: cell.look.has(Attribute::Italic),
                    color: colors.text,
                };
                add_a_letter(&mut letters, ink, (column, cells, text));
            }
        }
        Layers {
            fills: self.fills(stretch.row, fills),
            letters: self.letters(stretch.row, letters),
            lines: lines
                .into_iter()
                .flat_map(|runs| self.lines(stretch.row, runs))
                .collect(),
        }
    }

    fn lines_of(&self, look: Look, text: Rgb) -> [Option<(LineKind, Rgb)>; 3] {
        let color = self
            .colors
            .of(look.color_of_the_underline)
            .map_or(text, |color| self.paled(color));
        let underline = match look.underline {
            Underline::None => None,
            Underline::Straight => Some(LineKind::Straight),
            Underline::Double => Some(LineKind::Double),
            Underline::Curly => Some(LineKind::Curly),
            Underline::Dotted => Some(LineKind::Dotted),
            Underline::Dashed => Some(LineKind::Dashed),
        };
        let of_the_text = |attribute, kind| look.has(attribute).then_some((kind, text));
        [
            underline.map(|kind| (kind, color)),
            of_the_text(Attribute::StruckOut, LineKind::ThroughTheLetters),
            of_the_text(Attribute::Overlined, LineKind::AboveTheLetters),
        ]
    }

    fn point_at(&self, row: u16, column: u16) -> Point {
        self.grid.point_of(self.origin, CellPlace { row, column })
    }

    fn fills(&self, row: u16, fills: Runs<Rgb>) -> Vec<Item> {
        fills
            .into_runs()
            .into_iter()
            .map(|run| Item::Fill {
                area: self
                    .grid
                    .area_of(self.point_at(row, run.columns.start), run.count()),
                radius: 0.0,
                color: run.look.opaque(),
            })
            .collect()
    }

    fn letters(&self, row: u16, letters: Vec<(Ink, Clusters)>) -> Vec<Item> {
        letters
            .into_iter()
            .map(|(ink, clusters)| Item::Cells {
                point: self.point_at(row, 0),
                is_bold: ink.is_bold,
                is_italic: ink.is_italic,
                color: ink.color.opaque(),
                clusters,
            })
            .collect()
    }

    fn lines(&self, row: u16, lines: Runs<(LineKind, Rgb)>) -> Vec<Item> {
        lines
            .into_runs()
            .into_iter()
            .map(|run| {
                let (kind, color) = run.look;
                Item::Line {
                    point: self.point_at(row, run.columns.start),
                    cells: run.count(),
                    kind,
                    color: color.opaque(),
                }
            })
            .collect()
    }
}

fn add_a_letter(letters: &mut Vec<(Ink, Clusters)>, ink: Ink, letter: (u16, u8, &str)) {
    let (column, cells, text) = letter;
    match letters.last_mut() {
        Some((last, clusters)) if *last == ink => clusters.push((column, cells), text),
        Some(_) | None => {
            let mut clusters = Clusters::default();
            clusters.push((column, cells), text);
            letters.push((ink, clusters));
        }
    }
}
