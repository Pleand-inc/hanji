use std::mem;

use hanji_protocol::row::{Cell, FurtherPoints, Row, Style};

#[derive(Debug)]
pub struct Page {
    columns: u16,
    rows: Vec<Row>,
    written: Row,
    used: u16,
    column_of_the_last_letter: Option<u16>,
}

impl Page {
    pub fn rows_of(text: &str, columns: u16) -> Vec<Row> {
        let mut page = Self {
            columns,
            rows: Vec::new(),
            written: Row::default(),
            used: 0,
            column_of_the_last_letter: None,
        };
        for letter in text.chars() {
            match letter {
                '\n' => page.end_the_row(false),
                '\u{300}'..='\u{36F}' => page.add_to_the_last_letter(letter),
                ' ' => page.write(&[Cell::Empty]),
                '가'..='힣' => page.write(&[Cell::FirstOfTwo(letter), Cell::SecondOfTwo]),
                _ if letter.is_control() => {}
                _ => page.write(&[Cell::OneCell(letter)]),
            }
        }
        page.end_the_row(false);
        page.rows
    }

    fn end_the_row(&mut self, ends_softly: bool) {
        self.rows.push(Row {
            ends_softly,
            ..mem::take(&mut self.written)
        });
        self.used = 0;
        self.column_of_the_last_letter = None;
    }

    fn write(&mut self, cells: &[Cell]) {
        let width = cells.iter().map(|_| 1).sum::<u16>();
        if self.used + width > self.columns {
            self.end_the_row(true);
        }
        for cell in cells {
            self.written.add(*cell, Style::default());
        }
        self.column_of_the_last_letter = Some(self.used);
        self.used += width;
    }

    fn add_to_the_last_letter(&mut self, mark: char) {
        let Some(column) = self.column_of_the_last_letter else {
            return;
        };
        match self.written.further_points.last_mut() {
            Some(further) if further.column == column => further.points.push(mark),
            Some(_) | None => self.written.further_points.push(FurtherPoints {
                column,
                points: vec![mark],
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Page;
    use hanji_protocol::row::{Cell, FurtherPoints, Row, Stretch, Style};

    fn row(cells: &[Cell], ends_softly: bool) -> Row {
        Row {
            stretches: vec![Stretch {
                style: Style::default(),
                cells: cells.to_vec(),
            }],
            ends_softly,
            ..Row::default()
        }
    }

    #[test]
    fn a_text_wraps_at_the_last_column_and_ends_a_row_at_a_line_end() {
        let rows = Page::rows_of("ab 한\n\x1Bc", 4);
        let wide = [Cell::FirstOfTwo('한'), Cell::SecondOfTwo];
        assert_eq!(
            rows,
            [
                row(&[Cell::OneCell('a'), Cell::OneCell('b'), Cell::Empty], true),
                row(&wide, false),
                row(&[Cell::OneCell('c')], false),
            ]
        );
    }

    #[test]
    fn a_mark_is_in_the_cell_of_the_letter_before_it() {
        let rows = Page::rows_of("\u{301}ae\u{301}\u{302}", 4);
        assert_eq!(
            rows[0].further_points,
            [FurtherPoints {
                column: 1,
                points: vec!['\u{301}', '\u{302}'],
            }]
        );
    }
}
