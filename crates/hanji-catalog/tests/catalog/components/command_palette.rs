#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::NodeKind;

use crate::components::drawn::{Drawn, area, assert_near, children_of, color, drawn};

const PLACE: (u16, u16) = (560, 344);
const NAME_OF_THE_FIELD: &str = "명령 이름";
const NOTHING_IS_FOUND: &str = "맞는 명령이 없어요";
const START_OF_THE_TEXTS: f32 = 12.0;

struct Palette {
    whole: Drawn,
    head: Drawn,
    field: Drawn,
    list: Drawn,
    rows: Vec<Vec<Drawn>>,
}

impl Palette {
    fn as_high_as_its_commands((text, count): (&str, usize)) -> Self {
        Self::held_by("column", (text, count))
    }

    fn as_high_as_its_place(count: usize) -> Self {
        Self::held_by("row", ("", count))
    }

    fn held_by(holder: &str, (text, count): (&str, usize)) -> Self {
        let command = "(table :name 'new-tab :title \"새 탭\" :chosen #f)";
        let node = format!(
            "({holder} (command-palette-of (view-of '() #f appearance)
               (table :text \"{text}\" :commands (list {}))))",
            command.repeat(count)
        );
        let drawn = drawn(&node, PLACE, Appearance::Light);
        let [head, list] = children_of(&drawn[1..])[..] else {
            panic!("{drawn:?}");
        };
        Self {
            whole: drawn[1].clone(),
            head: head[0].clone(),
            field: head[1].clone(),
            list: list[0].clone(),
            rows: children_of(list).into_iter().map(<[_]>::to_vec).collect(),
        }
    }

    fn rows_seen_whole(&self) -> usize {
        let end = self.list.area.y + self.list.area.height;
        let rows = self.rows.iter().map(|row| row[0].area);
        rows.filter(|row| row.y + row.height <= end).count()
    }
}

#[test]
fn a_palette_with_every_command_holds_the_field_over_a_list_that_scrolls() {
    let palette = Palette::as_high_as_its_place(10);

    let style = &palette.whole.node.style;
    assert_eq!(palette.whole.area, area((0.0, 0.0), (560.0, 344.0)));
    assert_eq!(style.background, Some(color(0xf6_f6f8)));
    assert_near(style.radius, 10.0);
    assert_eq!(style.borders.around, Some(color(0xcf_cfd6)));
    assert_eq!(palette.head.area, area((0.0, 0.0), (560.0, 48.0)));
    let under_the_head = palette.head.node.style.borders.bottom;
    assert_eq!(under_the_head, Some(color(0xcf_cfd6)));
    let NodeKind::Scroll = palette.list.node.kind else {
        panic!("{:?}", palette.list.node);
    };
    assert_eq!(palette.rows.len(), 10);
    assert_eq!(palette.rows_seen_whole(), 8);
    for (place, row) in palette.rows.iter().enumerate() {
        let before = f32::from(u8::try_from(place).unwrap()) * 36.0;
        assert_eq!(row[0].area, area((4.0, 52.0 + before), (552.0, 36.0)));
        assert_near(row[1].area.x, START_OF_THE_TEXTS);
    }
}

#[test]
fn the_field_stands_in_the_middle_of_its_row_and_an_empty_one_shows_its_name() {
    for (typed, shown, written) in [
        ("", NAME_OF_THE_FIELD, 0x55_555c),
        ("서랍", "서랍", 0x1d_1d1f),
    ] {
        let field = Palette::as_high_as_its_commands((typed, 3)).field;

        assert!(field.node.is_the_find_field());
        assert_eq!(field.node.label.as_deref(), Some(NAME_OF_THE_FIELD));
        let text = field.text();
        assert_eq!(text.text, shown);
        assert_near(text.size, 14.0);
        assert_eq!(text.color, Some(color(written)));
        assert_near(field.area.x, START_OF_THE_TEXTS);
        assert_near(field.middle_of_the_height(), 24.0);
    }
}

#[test]
fn a_palette_is_as_high_as_its_commands_and_says_when_there_is_none() {
    let with_three = Palette::as_high_as_its_commands(("서랍", 3));
    let without_one = Palette::as_high_as_its_commands(("zzz", 0));

    assert_near(with_three.whole.area.height, 164.0);
    assert_near(without_one.whole.area.height, 92.0);
    let [row, words] = &without_one.rows[0][..] else {
        panic!("{:?}", without_one.rows);
    };
    assert_near(row.area.height, 36.0);
    assert_eq!(row.node.on_click, None);
    assert_eq!(words.node.on_click, None);
    let text = words.text();
    assert_eq!(text.text, NOTHING_IS_FOUND);
    assert_near(text.size, 13.0);
    assert_eq!(text.color, Some(color(0x55_555c)));
    assert_eq!(
        words.area.x.total_cmp(&with_three.rows[0][1].area.x),
        std::cmp::Ordering::Equal
    );
}
