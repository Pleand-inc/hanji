use std::ops::Range;

use hanji_configuration::description::CursorShape;
use hanji_configuration::pipe::elements::{CellPlace, Element, ElementKind, TextOfATerminal};
use hanji_configuration::pipe::picture::{Clusters, CursorForm, Item, LineKind};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::terminal::look::Attribute;
use hanji_configuration::whole_numbers::whole_part_of;

use crate::drawing::cells::{BLANK, Layers, Painter, Stretch};
use crate::drawing::composition::{Composition, PlacedComposition};
use crate::drawing::scene::Situation;
use crate::drawing::screen::{Cursor, Dimensions, Row, Screen};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Selection {
    pub start: CellPlace,
    pub end: CellPlace,
}

impl Selection {
    fn columns_in(self, row: u16) -> Range<u16> {
        if row < self.start.row || row > self.end.row {
            return 0..0;
        }
        let start = if row == self.start.row {
            self.start.column
        } else {
            0
        };
        let end = if row == self.end.row {
            self.end.column
        } else {
            u16::MAX
        };
        start..end
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct ShownTerminal {
    pub number: u32,
    pub label: String,
    pub area: Area,
    pub screen: Screen,
    pub selection: Option<Selection>,
    pub link_under_the_pointer: Option<Selection>,
    pub matches: Vec<Selection>,
    pub current_match: Option<Selection>,
    pub composition: Composition,
    pub is_focused: bool,
    pub is_lost: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct View {
    first: CellPlace,
    end: CellPlace,
}

impl View {
    fn rows(self) -> Range<u16> {
        self.first.row..self.end.row
    }

    fn within(self, place: CellPlace) -> CellPlace {
        if place.row < self.first.row {
            return CellPlace::default();
        }
        if place.row >= self.end.row {
            return CellPlace {
                row: self.end.row - self.first.row,
                column: 0,
            };
        }
        CellPlace {
            row: place.row - self.first.row,
            column: place
                .column
                .clamp(self.first.column, self.end.column)
                .saturating_sub(self.first.column),
        }
    }
}

fn first_shown(count: u16, room: u16, end_to_show: u16) -> u16 {
    if count <= room {
        0
    } else {
        end_to_show.min(count).saturating_sub(room)
    }
}

fn lines_under(underlined: Selection, view: View, painter: &Painter) -> Vec<Item> {
    let line_in = |row: u16| {
        let columns = underlined.columns_in(row);
        let start = columns.start.max(view.first.column);
        let end = columns.end.min(view.end.column);
        let place = CellPlace { row, column: start };
        (start < end).then(|| Item::Line {
            point: painter.grid.point_of(painter.origin, place),
            cells: end - start,
            kind: LineKind::Straight,
            color: painter.colors.text.opaque(),
        })
    };
    view.rows().filter_map(line_in).collect()
}

fn is_composing(terminal: &ShownTerminal) -> bool {
    terminal.is_focused && !terminal.composition.is_empty()
}

impl ShownTerminal {
    #[must_use]
    pub fn items(&self, situation: &Situation) -> Vec<Item> {
        let mut items = self.items_of_its_cells(situation);
        if self.is_focused && !situation.a_question_or_field_takes_the_keys {
            let painter = self.painter(situation, self.view(situation));
            items.push(Item::PlaceOfTheInput(self.place_of_the_input(&painter)));
        }
        items
    }

    #[must_use]
    pub fn items_of_its_cells(&self, situation: &Situation) -> Vec<Item> {
        let view = self.view(situation);
        let painter = self.painter(situation, view);
        let mut items = vec![Item::Clip(self.area)];
        items.extend(self.rows_in(view, &painter));
        for underlined in self.link_under_the_pointer.iter().chain(&self.matches) {
            items.extend(lines_under(*underlined, view, &painter));
        }
        if is_composing(self) {
            items.extend(composition_items(
                &self.placed_composition(),
                &painter,
                self.cursor().place.row,
            ));
        } else {
            items.extend(self.cursor_items(situation, &painter));
        }
        items.push(Item::EndOfTheClip);
        items
    }

    fn cursor(&self) -> Cursor {
        self.screen.cursor()
    }

    #[must_use]
    pub fn nearest_cell_to(&self, point: Point, situation: &Situation) -> CellPlace {
        let view = self.view(situation);
        let origin = self.painter(situation, view).origin;
        let cell = situation.grid.cell;
        let cells_before = |distance: f32, extent: f32| whole_part_of((distance / extent).max(0.0));
        let last_of = |end: u16, first: u16| end.saturating_sub(1).max(first);
        CellPlace {
            row: cells_before(point.y - origin.y, cell.height)
                .clamp(view.first.row, last_of(view.end.row, view.first.row)),
            column: cells_before(point.x - origin.x, cell.width).clamp(
                view.first.column,
                last_of(view.end.column, view.first.column),
            ),
        }
    }

    fn whole_characters_selected(&self) -> Option<Selection> {
        let Selection { start, end } = self.selection?;
        let first_column_at = |place: CellPlace| {
            self.screen.row(place.row).map_or(place.column, |row| {
                row.first_column_of_the_character_at(place.column)
            })
        };
        let cuts_a_character = first_column_at(end) < end.column;
        Some(Selection {
            start: CellPlace {
                row: start.row,
                column: first_column_at(start),
            },
            end: CellPlace {
                row: end.row,
                column: end.column + u16::from(cuts_a_character),
            },
        })
    }

    fn placed_composition(&self) -> PlacedComposition {
        let Dimensions { columns, .. } = self.screen.dimensions();
        self.composition
            .placed_in_a_row_of(columns, self.cursor().place.column)
    }

    fn character_under_the_cursor(&self) -> (CellPlace, u8) {
        let CellPlace { row, column } = self.cursor().place;
        let Some(cells) = self.screen.row(row) else {
            return (CellPlace { row, column }, 1);
        };
        let first = CellPlace {
            row,
            column: cells.first_column_of_the_character_at(column),
        };
        (first, cells.cells_of_the_character_at(column))
    }

    fn view(&self, situation: &Situation) -> View {
        let room = situation.grid.room_in(self.area).dimensions;
        let Dimensions { columns, rows } = self.screen.dimensions();
        let end_of_the_columns_to_show = if is_composing(self) {
            let placed = self.placed_composition();
            placed.column + placed.cells
        } else {
            let (first, cells) = self.character_under_the_cursor();
            first.column + u16::from(cells)
        };
        let first = CellPlace {
            row: first_shown(rows, room.rows, self.cursor().place.row.saturating_add(1)),
            column: first_shown(columns, room.columns, end_of_the_columns_to_show),
        };
        View {
            first,
            end: CellPlace {
                row: rows.min(first.row + room.rows),
                column: columns.min(first.column + room.columns),
            },
        }
    }

    fn painter(&self, situation: &Situation, view: View) -> Painter {
        let grid = situation.grid;
        let corner = grid.corner_of_the_cells_in(self.area);
        let hidden_part = grid.point_of(Point::default(), view.first);
        Painter {
            grid,
            origin: Point {
                x: corner.x - hidden_part.x,
                y: corner.y - hidden_part.y,
            },
            colors: situation.colors,
            bold_is_bright: situation.bold_is_bright,
            is_faint: self.is_lost,
        }
    }

    fn rows_in(&self, view: View, painter: &Painter) -> Vec<Item> {
        let mut layers = Layers::default();
        let selection = self
            .current_match
            .or_else(|| self.whole_characters_selected());
        for number in view.rows() {
            let Some(row) = self.screen.row(number) else {
                continue;
            };
            let stretch = Stretch {
                row: number,
                columns: row.first_column_of_the_character_at(view.first.column)..view.end.column,
                selected: selection.map_or(0..0, |selection| selection.columns_in(number)),
            };
            let of_the_row = painter.paint(row, &stretch);
            layers.fills.extend(of_the_row.fills);
            layers.letters.extend(of_the_row.letters);
            layers.lines.extend(of_the_row.lines);
        }
        let Layers {
            mut fills,
            letters,
            lines,
        } = layers;
        fills.extend(letters);
        fills.extend(lines);
        fills
    }

    fn form_of_the_cursor(&self, situation: &Situation) -> CursorForm {
        let takes_the_keys =
            self.is_focused && situation.is_active && !situation.a_question_or_field_takes_the_keys;
        if !takes_the_keys {
            return CursorForm::Outline;
        }
        match self.cursor().shape.unwrap_or(situation.cursor.shape) {
            CursorShape::Block => CursorForm::Block,
            CursorShape::Bar => CursorForm::Bar,
            CursorShape::Underline => CursorForm::Underline,
        }
    }

    #[must_use]
    pub fn has_a_blinking_cursor(&self, situation: &Situation) -> bool {
        !self.is_lost
            && !self.cursor().is_hidden
            && !is_composing(self)
            && self.form_of_the_cursor(situation) != CursorForm::Outline
            && self.cursor().blinks.unwrap_or(situation.cursor.blinks)
    }

    fn cursor_items(&self, situation: &Situation, painter: &Painter) -> Vec<Item> {
        let is_between_two_blinks =
            self.has_a_blinking_cursor(situation) && !situation.step.is_the_cursor_drawn;
        if self.is_lost || self.cursor().is_hidden || is_between_two_blinks {
            return Vec::new();
        }
        let (place, cells) = self.character_under_the_cursor();
        let form = self.form_of_the_cursor(situation);
        let mut items = vec![Item::Cursor {
            point: painter.grid.point_of(painter.origin, place),
            cells,
            form,
            color: painter.colors.cursor.opaque(),
        }];
        if form == CursorForm::Block
            && let Some(row) = self.screen.row(place.row)
        {
            items.extend(letter_in_a_block(row, place, painter));
        }
        items
    }

    fn place_of_the_input(&self, painter: &Painter) -> Area {
        let (place, cells) = if is_composing(self) {
            let placed = self.placed_composition();
            let place = CellPlace {
                row: self.cursor().place.row,
                column: placed.column,
            };
            (place, placed.cells)
        } else {
            let (place, cells) = self.character_under_the_cursor();
            (place, u16::from(cells))
        };
        let point = painter.grid.point_of(painter.origin, place);
        painter.grid.area_of(point, cells)
    }

    #[must_use]
    pub fn row_of_the_cursor(&self, situation: &Situation) -> Option<Area> {
        if self.is_lost || self.cursor().is_hidden {
            return None;
        }
        let painter = self.painter(situation, self.view(situation));
        let cursor = self.place_of_the_input(&painter);
        Some(Area {
            x: self.area.x,
            width: self.area.width,
            ..cursor
        })
    }

    #[must_use]
    pub fn element(&self, situation: &Situation) -> Element {
        let view = self.view(situation);
        let cursor = self.cursor().place;
        let (start, end) = self
            .whole_characters_selected()
            .map_or((cursor, cursor), |selection| {
                (selection.start, selection.end)
            });
        Element {
            number: self.number,
            list: None,
            area: situation.grid.area_of_the_cells_in(self.area),
            label: self.label.clone(),
            has_a_menu: false,
            kind: ElementKind::Terminal(TextOfATerminal {
                cell: situation.grid.cell,
                is_focused: self.is_focused,
                start: view.within(start),
                end: view.within(end),
                rows: view
                    .rows()
                    .map(|row| {
                        self.screen
                            .row(row)
                            .map_or_else(Clusters::default, |row| text_of(row, view))
                    })
                    .collect(),
            }),
        }
    }
}

fn text_of(row: &Row, view: View) -> Clusters {
    let mut clusters = Clusters::default();
    let mut waiting = Vec::new();
    for column in view.first.column..view.end.column {
        let Some((_, text)) = row.cell(column) else {
            break;
        };
        if text.is_empty() {
            continue;
        }
        waiting.push((column, text));
        if text == BLANK {
            continue;
        }
        for (column, text) in waiting.drain(..) {
            let cells = row.cells_of_the_character_at(column);
            clusters.push((column - view.first.column, cells), text);
        }
    }
    clusters
}

fn letter_in_a_block(row: &Row, place: CellPlace, painter: &Painter) -> Option<Item> {
    let (cell, text) = row.cell(place.column)?;
    if text.is_empty() || cell.look.has(Attribute::Hidden) {
        return None;
    }
    let of_the_cell = painter.colors_of(cell.look, false);
    let background = of_the_cell.background.unwrap_or(painter.colors.background);
    let colors = painter.colors;
    let farther_of_its_own = colors.cursor.farther_of(background, of_the_cell.text);
    let mut clusters = Clusters::default();
    clusters.push((0, row.cells_of_the_character_at(place.column)), text);
    Some(Item::Cells {
        point: painter.grid.point_of(painter.origin, place),
        is_bold: cell.look.has(Attribute::Bold),
        is_italic: cell.look.has(Attribute::Italic),
        color: colors.cursor_text.unwrap_or(farther_of_its_own).opaque(),
        clusters,
    })
}

fn composition_items(placed: &PlacedComposition, painter: &Painter, row: u16) -> Vec<Item> {
    let place = CellPlace {
        row,
        column: placed.column,
    };
    let point = painter.grid.point_of(painter.origin, place);
    let color = painter.colors.text.opaque();
    vec![
        Item::Fill {
            area: painter.grid.area_of(point, placed.cells),
            radius: 0.0,
            color: painter.colors.background.opaque(),
        },
        Item::Cells {
            point,
            is_bold: false,
            is_italic: false,
            color,
            clusters: placed.clusters.clone(),
        },
        Item::Line {
            point,
            cells: placed.cells,
            kind: LineKind::Straight,
            color,
        },
    ]
}
