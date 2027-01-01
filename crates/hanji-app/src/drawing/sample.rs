use hanji_configuration::drawn_shape::PlaceOfASample;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::terminal::look::{Attribute, ColorOfACell, Look};
use hanji_engine::unicode::cells_of;

use crate::drawing::scene::Situation;
use crate::drawing::screen::{Cursor, Dimensions, Kind, Row, Screen, ScreenInUse, ScreenPart};
use crate::drawing::terminal::ShownTerminal;

const GREEN: ColorOfACell = ColorOfACell::OfThePalette(2);
const COMMAND: &str = "$ pnpm run test";
const VERDICT: &str = "통과";
const COUNT: &str = " 84개, 한글과 English 123";
const PROMPT: &str = "$ ";
const COLUMNS: u16 = 30;
const PLACE_OF_THE_CURSOR: CellPlace = CellPlace { row: 2, column: 2 };

fn row_of(words: &[(&str, Look)]) -> Row {
    let mut row = Row::default();
    for (text, look) in words {
        for letter in text.chars() {
            let letter_as_text = letter.to_string();
            if cells_of(&[letter]) == 2 {
                row.push((Kind::FirstOfTwo, *look), &letter_as_text);
                row.push((Kind::SecondOfTwo, *look), "");
            } else {
                row.push((Kind::OneCell, *look), &letter_as_text);
            }
        }
    }
    row
}

fn screen() -> Screen {
    let plain = Look::default();
    let verdict = Look {
        text: GREEN,
        ..Look::default().with(Attribute::Bold)
    };
    let rows = [
        row_of(&[(COMMAND, plain)]),
        row_of(&[(VERDICT, verdict), (COUNT, plain)]),
        row_of(&[(PROMPT, plain)]),
    ];
    let mut screen = Screen::default();
    screen.take(ScreenPart {
        dimensions: Dimensions {
            columns: COLUMNS,
            rows: 3,
        },
        in_use: ScreenInUse::Alternate,
        numbering: 0,
        cursor: Cursor {
            place: PLACE_OF_THE_CURSOR,
            ..Cursor::default()
        },
        changed_rows: (0..).zip(rows).collect(),
        is_followed_by_more: false,
    });
    screen
}

fn terminal_in(area: Area) -> ShownTerminal {
    ShownTerminal {
        area,
        screen: screen(),
        is_focused: true,
        ..ShownTerminal::default()
    }
}

fn as_if_it_took_the_keys(situation: &Situation) -> Situation {
    Situation {
        grid: situation.grid.with_a_margin_of(0.0),
        a_question_or_field_takes_the_keys: false,
        ..*situation
    }
}

#[must_use]
pub fn items_of_the_sample(place: PlaceOfASample, situation: &Situation) -> Vec<Item> {
    let PlaceOfASample {
        area,
        radius,
        padding,
    } = place;
    let situation = as_if_it_took_the_keys(situation);
    let place_of_the_letters = Area {
        x: area.x + padding,
        y: area.y + padding,
        width: (area.width - 2.0 * padding).max(0.0),
        height: (area.height - 2.0 * padding).max(situation.grid.cell.height),
    };
    let ground = Item::Fill {
        area,
        radius,
        color: situation
            .colors
            .background
            .with_an_opacity_of(situation.opacity),
    };
    let mut items = vec![ground, Item::Clip(area)];
    items.extend(terminal_in(place_of_the_letters).items_of_its_cells(&situation));
    items.push(Item::EndOfTheClip);
    items
}

#[must_use]
pub fn blinks_in_the_sample(situation: &Situation) -> bool {
    terminal_in(Area::default()).has_a_blinking_cursor(&as_if_it_took_the_keys(situation))
}
