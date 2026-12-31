use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::picture::{Field, TextLook};
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::terminal::colors::Colors;

use crate::others::panel::{NUMBER_OF_THE_LIST, Panel, PanelButton, Part, Row};
use crate::others::placed_panel::{PlacedPanel, PlacedPress};
use crate::own_look::{
    BLANK_BETWEEN_THE_BUTTONS, Emphasis, HEIGHT_OF_A_BUTTON, LEAST_HEIGHT_OF_A_ROW,
    LEAST_WIDTH_OF_A_BUTTON, OwnLook, POINTS_OF_A_SMALL_TEXT, POINTS_OF_A_TEXT, POINTS_OF_A_TITLE,
    RADIUS_OF_A_BUTTON, RADIUS_OF_A_SURFACE, THICKNESS_OF_AN_EDGE, bold_text, line_of_text,
    plain_text,
};
use crate::text_field::PartsOfTheField;

const POINTS_OF_A_CODE: f32 = 28.0;
const WIDEST_PANEL: f32 = 560.0;
const BLANK_AROUND: f32 = 24.0;
const BLANK_BETWEEN_THE_LINES: f32 = 4.0;
const BLANK_BETWEEN_THE_PARTS: f32 = 10.0;
const BLANK_ABOVE_A_SECTION: f32 = 14.0;
const BLANK_IN_A_BUTTON: f32 = 12.0;
const BLANK_IN_A_SURFACE: f32 = 12.0;
const BLANK_ABOVE_THE_WORDS_OF_A_ROW: f32 = 10.0;
const BLANK_AROUND_WHAT_IS_CHOSEN: f32 = 4.0;
const LEAST_WIDTH_BESIDE_THE_BUTTONS: f32 = 160.0;
const PART_OF_A_WIDE_LETTER: f32 = 0.95;
const PART_OF_A_NARROW_LETTER: f32 = 0.58;

fn wider(area: Area, by: f32) -> Area {
    Area {
        x: area.x - by,
        width: 2.0f32.mul_add(by, area.width),
        ..area
    }
}

fn inside_of(area: Area, blank: f32) -> Area {
    Area {
        y: area.y + blank,
        height: 2.0f32.mul_add(-blank, area.height),
        ..wider(area, -blank)
    }
}

fn width_of(text: &str, points: f32) -> f32 {
    text.chars()
        .map(|letter| {
            if letter.is_ascii() {
                PART_OF_A_NARROW_LETTER
            } else {
                PART_OF_A_WIDE_LETTER
            }
        })
        .sum::<f32>()
        * points
}

fn width_of_the_button(button: &PanelButton) -> f32 {
    let of_the_words = width_of(button.title, POINTS_OF_A_SMALL_TEXT);
    2.0f32
        .mul_add(BLANK_IN_A_BUTTON, of_the_words)
        .max(LEAST_WIDTH_OF_A_BUTTON)
}

fn width_beside_the_words(buttons: &[PanelButton]) -> f32 {
    buttons
        .iter()
        .map(|button| width_of_the_button(button) + BLANK_BETWEEN_THE_BUTTONS)
        .sum()
}

fn places_of(buttons: &[PanelButton], width: f32) -> Vec<(f32, f32)> {
    let (mut x, mut y) = (0.0, 0.0);
    let mut places = Vec::new();
    for button in buttons {
        let wide = width_of_the_button(button);
        if x > 0.0 && x + wide > width {
            x = 0.0;
            y += HEIGHT_OF_A_BUTTON + BLANK_BETWEEN_THE_BUTTONS;
        }
        places.push((x, y));
        x += wide + BLANK_BETWEEN_THE_BUTTONS;
    }
    places
}

fn lines_within(text: &str, (width, points): (f32, f32)) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || width_of(&longer, points) <= width {
            line = longer;
        } else {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    lines.push(line);
    lines
}

struct Words {
    lines: Vec<(Area, String)>,
    look: TextLook,
    whole: Area,
}

struct Placing {
    look: OwnLook,
    line: f32,
    placed: PlacedPanel,
    y: f32,
}

impl Placing {
    fn row_of(&self, height: f32) -> Area {
        Area {
            y: self.y,
            height,
            ..self.placed.inside
        }
    }

    fn read_aloud(&mut self, (area, label): (Area, String), kind: ElementKind) -> u32 {
        let count = u32::try_from(self.placed.elements.len()).unwrap_or(0);
        let number = NUMBER_OF_THE_LIST + 1 + count;
        let list = matches!(kind, ElementKind::EntryOfAList { .. }).then_some(NUMBER_OF_THE_LIST);
        self.placed.elements.push(Element {
            number,
            list,
            area,
            label,
            has_a_menu: false,
            kind,
        });
        number
    }

    fn words(&self, text: &str, (place, look): (Area, TextLook)) -> Words {
        let height = self.line * look.size;
        let mut y = place.y;
        let mut lines = Vec::new();
        for line in lines_within(text, (place.width, look.size)) {
            lines.push((Area { y, height, ..place }, line));
            y += height + BLANK_BETWEEN_THE_LINES;
        }
        Words {
            lines,
            look,
            whole: Area {
                height: y - BLANK_BETWEEN_THE_LINES - place.y,
                ..place
            },
        }
    }

    fn draw(&mut self, words: &Words, color: Color) {
        let lines = words.lines.iter();
        self.placed
            .shapes
            .extend(lines.map(|(area, line)| line_of_text((*area, line), (words.look, color))));
    }

    fn text(&mut self, text: &str, (look, color): (TextLook, Color)) {
        let words = self.words(text, (self.row_of(0.0), look));
        self.draw(&words, color);
        self.read_aloud((words.whole, text.to_owned()), ElementKind::Text);
        self.y += words.whole.height + BLANK_BETWEEN_THE_PARTS;
    }

    fn button(&mut self, button: &PanelButton, (x, y): (f32, f32)) {
        let area = Area {
            x,
            y,
            width: width_of_the_button(button),
            height: HEIGHT_OF_A_BUTTON,
        };
        let emphasis = if button.is_the_first_choice {
            Emphasis::FirstChoice
        } else {
            Emphasis::OtherChoice
        };
        self.placed
            .shapes
            .extend(self.look.button((area, button.title), emphasis));
        let number = self.read_aloud((area, button.title.to_owned()), ElementKind::Button);
        self.placed.presses.push(PlacedPress {
            area,
            number,
            press: button.press,
        });
    }

    fn buttons_from(&mut self, buttons: &[PanelButton], y: f32) -> f32 {
        let inside = self.placed.inside;
        let mut end = y;
        for (button, (right, down)) in buttons.iter().zip(places_of(buttons, inside.width)) {
            self.button(button, (inside.x + right, y + down));
            end = y + down + HEIGHT_OF_A_BUTTON;
        }
        end
    }

    fn buttons(&mut self, buttons: &[PanelButton]) {
        self.y = self.buttons_from(buttons, self.y) + BLANK_BETWEEN_THE_PARTS;
    }

    fn buttons_at_the_right(&mut self, buttons: &[PanelButton], area: Area) {
        let mut x = area.x + area.width - width_beside_the_words(buttons);
        for button in buttons {
            x += BLANK_BETWEEN_THE_BUTTONS;
            self.button(
                button,
                (x, area.y + (area.height - HEIGHT_OF_A_BUTTON) / 2.0),
            );
            x += width_of_the_button(button);
        }
    }

    fn title(&mut self, text: &str, buttons: &[PanelButton]) {
        let height = (self.line * POINTS_OF_A_TITLE).max(if buttons.is_empty() {
            0.0
        } else {
            HEIGHT_OF_A_BUTTON
        });
        let area = self.row_of(height);
        let of_the_words = Area {
            width: area.width - width_beside_the_words(buttons),
            ..area
        };
        let words = line_of_text(
            (of_the_words, text),
            (bold_text(POINTS_OF_A_TITLE), self.look.text),
        );
        self.placed.shapes.push(words);
        self.read_aloud((of_the_words, text.to_owned()), ElementKind::Text);
        self.buttons_at_the_right(buttons, area);
        self.y += height + BLANK_BETWEEN_THE_PARTS;
    }

    fn has_room_beside_the_buttons_of(&self, row: &Row) -> bool {
        let width = self.placed.inside.width - width_beside_the_words(&row.buttons);
        row.buttons.is_empty() || width >= LEAST_WIDTH_BESIDE_THE_BUTTONS
    }

    fn height_of_the_buttons_below_the_words_of(&self, row: &Row) -> f32 {
        if self.has_room_beside_the_buttons_of(row) {
            return 0.0;
        }
        let places = places_of(&row.buttons, self.placed.inside.width);
        let last = places.last().map_or(0.0, |(_, down)| *down);
        BLANK_BETWEEN_THE_BUTTONS + last + HEIGHT_OF_A_BUTTON
    }

    fn words_of_the_row(&self, row: &Row) -> Vec<Words> {
        let beside = if self.has_room_beside_the_buttons_of(row) {
            width_beside_the_words(&row.buttons)
        } else {
            0.0
        };
        let mut place = Area {
            y: self.y + BLANK_ABOVE_THE_WORDS_OF_A_ROW,
            width: self.placed.inside.width - beside,
            ..self.placed.inside
        };
        let supporting = row.notes.iter().chain(&row.texts);
        let texts = [(row.text.as_str(), plain_text(POINTS_OF_A_TEXT))]
            .into_iter()
            .chain(supporting.map(|text| (text.as_str(), plain_text(POINTS_OF_A_SMALL_TEXT))));
        let mut words = Vec::new();
        for (text, look) in texts {
            let one = self.words(text, (place, look));
            place.y += one.whole.height + BLANK_BETWEEN_THE_LINES;
            words.push(one);
        }
        words
    }

    fn row(&mut self, row: &Row) {
        let mut words = self.words_of_the_row(row);
        let end = words
            .last()
            .map_or(self.y, |last| last.whole.y + last.whole.height);
        let below = self.height_of_the_buttons_below_the_words_of(row);
        let needed = end + below + BLANK_ABOVE_THE_WORDS_OF_A_ROW - self.y;
        let height = needed.max(LEAST_HEIGHT_OF_A_ROW);
        let lower = (height - needed) / 2.0;
        for one in &mut words {
            one.whole.y += lower;
            for (area, _) in &mut one.lines {
                area.y += lower;
            }
        }
        let inside = self.row_of(height);
        let area = wider(inside, BLANK_IN_A_SURFACE);
        if row.is_selected {
            self.placed.shapes.push(Shape::Fill {
                area: inside_of(area, BLANK_AROUND_WHAT_IS_CHOSEN),
                radius: RADIUS_OF_A_BUTTON,
                color: self.look.chosen,
            });
        }
        let of_what_supports = std::iter::repeat(self.look.quiet_text);
        let colors = [self.look.text].into_iter().chain(of_what_supports);
        for (one, color) in words.iter().zip(colors) {
            self.draw(one, color);
        }
        let label = [vec![row.text.clone()], row.notes.clone()].concat();
        let kind = ElementKind::EntryOfAList {
            is_selected: row.is_selected,
        };
        let number = self.read_aloud((area, label.join(". ")), kind);
        let of_the_texts = words.iter().skip(1 + row.notes.len());
        for (one, text) in of_the_texts.zip(&row.texts) {
            self.read_aloud((one.whole, text.clone()), ElementKind::Text);
        }
        if self.has_room_beside_the_buttons_of(row) {
            self.buttons_at_the_right(&row.buttons, inside);
        } else {
            self.buttons_from(&row.buttons, end + lower + BLANK_BETWEEN_THE_BUTTONS);
        }
        self.placed
            .presses
            .extend(row.press.map(|press| PlacedPress {
                area,
                number,
                press,
            }));
        self.y += height;
    }

    fn rows(&mut self, parts: &[Part]) {
        let start = self.y;
        let below = self.placed.shapes.len();
        let mut lines = Vec::new();
        for part in parts {
            let Part::Row(row) = part else {
                continue;
            };
            if self.y > start {
                lines.push(Shape::Fill {
                    area: self.row_of(THICKNESS_OF_AN_EDGE),
                    radius: 0.0,
                    color: self.look.edge,
                });
                self.y += THICKNESS_OF_AN_EDGE;
            }
            self.row(row);
        }
        let of_the_words = Area {
            y: start,
            height: self.y - start,
            ..self.placed.inside
        };
        let area = wider(of_the_words, BLANK_IN_A_SURFACE);
        let of_the_rows = self.placed.shapes.split_off(below);
        self.placed.shapes.push(Shape::Fill {
            area,
            radius: RADIUS_OF_A_SURFACE,
            color: self.look.surface,
        });
        self.placed
            .shapes
            .push(self.look.outline_of(area, RADIUS_OF_A_SURFACE));
        self.placed.shapes.extend(lines);
        self.placed.shapes.extend(of_the_rows);
        self.y += BLANK_BETWEEN_THE_PARTS;
    }

    fn field(&mut self, parts: &PartsOfTheField) {
        let area = self.row_of(HEIGHT_OF_A_BUTTON);
        self.placed
            .shapes
            .push(self.look.outline_of(area, RADIUS_OF_A_BUTTON));
        self.placed.shapes.push(Shape::Field(Field {
            area: wider(area, -BLANK_IN_A_BUTTON),
            look: plain_text(POINTS_OF_A_TEXT),
            color: self.look.text,
            color_of_the_cursor: self.look.text,
            color_of_the_selection: self.look.chosen,
            before: parts.before.clone(),
            selected: parts.selected.clone(),
            composition: parts.composition.clone(),
            after: parts.after.clone(),
        }));
        let text = [
            parts.before.as_str(),
            &parts.selected,
            &parts.composition,
            &parts.after,
        ]
        .concat();
        self.read_aloud((area, text), ElementKind::Text);
        self.y += HEIGHT_OF_A_BUTTON + BLANK_BETWEEN_THE_PARTS;
    }

    fn part(&mut self, part: &Part) {
        match part {
            Part::Title(text, buttons) => self.title(text, buttons),
            Part::Section(text) => {
                self.y += BLANK_ABOVE_A_SECTION;
                self.text(text, (bold_text(POINTS_OF_A_TEXT), self.look.text));
            }
            Part::Text(text) => self.text(text, (plain_text(POINTS_OF_A_TEXT), self.look.text)),
            Part::QuietText(text) => {
                self.text(
                    text,
                    (plain_text(POINTS_OF_A_SMALL_TEXT), self.look.quiet_text),
                );
            }
            Part::Code(digits) => self.text(digits, (bold_text(POINTS_OF_A_CODE), self.look.text)),
            Part::Row(_) => self.rows(std::slice::from_ref(part)),
            Part::Buttons(buttons) => self.buttons(buttons),
            Part::ButtonsApart(buttons) => {
                self.y += BLANK_ABOVE_A_SECTION;
                self.buttons(buttons);
            }
            Part::Field(parts) => self.field(parts),
        }
    }
}

fn is_a_row(part: &Part) -> bool {
    matches!(part, Part::Row(_))
}

impl Panel {
    #[must_use]
    pub fn within(
        &self,
        (window, scrolled): (Area, f32),
        (line, colors): (f32, &Colors),
    ) -> PlacedPanel {
        let width =
            (window.width - 2.0 * BLANK_AROUND).clamp(0.0, WIDEST_PANEL + 2.0 * BLANK_AROUND);
        let whole = Area {
            x: window.x + (window.width - width) / 2.0,
            y: window.y + BLANK_AROUND,
            width,
            height: (window.height - 2.0 * BLANK_AROUND).max(0.0),
        };
        let inside = Area {
            x: whole.x + BLANK_AROUND,
            width: (whole.width - 2.0 * BLANK_AROUND).max(0.0),
            ..whole
        };
        let mut placing = Placing {
            look: OwnLook::of(colors),
            line,
            y: whole.y + BLANK_AROUND - scrolled,
            placed: PlacedPanel::empty((whole, inside)),
        };
        for parts in self
            .parts
            .chunk_by(|one, next| is_a_row(one) && is_a_row(next))
        {
            match parts {
                [only] => placing.part(only),
                rows => placing.rows(rows),
            }
        }
        let end = placing.y + scrolled + BLANK_AROUND - BLANK_BETWEEN_THE_PARTS;
        placing.placed.that_ends_at(end)
    }
}
