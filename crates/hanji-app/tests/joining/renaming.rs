#![cfg(test)]

use hanji_configuration::pipe::picture::{Field, Item, TextAlign};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Tab, TabChange};

use crate::as_shipped::middle_of_the_row;
use crate::configurations::{save, that_reads_again};
use crate::drawn::{PLAIN_WINDOW, described, last_picture};
use crate::holder_of_a_test::HolderOfATest;
use crate::lists::{click_at, entries};
use crate::names::{field, names_asked_for};
use crate::pressed_keys::{ENTER, ESCAPE, LEFT, command, named, with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, row_of_the_list, tab, tabs};

const RIGHT: u16 = 0x7C;
const FAMILY_OF_25_BYTES: &str = "👨\u{200D}👩\u{200D}👧\u{200D}👦";

fn named_tab(number: u64, name: &str) -> Tab {
    Tab {
        name: name.to_owned(),
        ..tab(number)
    }
}

pub fn double_click_at(world: &mut World, point: Point) {
    click_at(world, (point, 1_000));
    click_at(world, (point, 1_200));
}

fn text_in_the_field(world: &World) -> Option<String> {
    let field = field(world)?;
    Some([field.before.as_str(), &field.selected, &field.after].concat())
}

fn name_of_64_characters_and_1_024_bytes() -> String {
    let name = FAMILY_OF_25_BYTES.repeat(40) + &"b".repeat(24);
    assert_eq!(name.len(), 1_024);
    name
}

#[test]
fn a_name_given_in_a_row_is_asked_for_and_the_keyboard_is_back_in_the_tab() {
    let mut world = World::of(tabs(3));
    world.forget();
    double_click_at(&mut world, row_of_the_list(1));
    world.compose("결제");
    world.confirm("결제");
    world.press_and_let_go(named(ENTER));
    assert_eq!(
        changes(&world),
        [&TabChange::Name {
            tab: TabNumber(2),
            name: "결제".to_owned(),
        }]
    );
    assert_eq!(world.typed(20), "");
    world.tell_the_tabs(vec![tab(1), named_tab(2, "결제"), tab(3)]);
    let names: Vec<&str> = entries(&world).into_iter().map(|(name, ..)| name).collect();
    assert_eq!(names, ["탭 1", "결제", "탭 3"]);
    world.type_text("y");
    assert_eq!(world.typed(20), "y");
}

fn field_with_a_part_selected(user: &str) -> Field {
    let mut world = that_reads_again(tabs(1));
    save(&mut world, user);
    world.press_and_let_go(command("r"));
    world.press_and_let_go(with(named(LEFT), &[Modifier::Shift]));
    field(&world).unwrap().clone()
}

#[test]
fn a_selected_part_of_a_name_keeps_its_color_beside_one_for_selected_text() {
    let with_the_color = field_with_a_part_selected(
        "(set-options! :light-colors (table :selection-text \"#fefefe\"))",
    );

    assert_eq!(
        (
            with_the_color.selected.as_str(),
            with_the_color.after.as_str()
        ),
        ("탭 ", "1")
    );
    assert_eq!(with_the_color, field_with_a_part_selected(""));
}

fn places_of_the_words(world: &World, name: &str) -> Vec<TextAlign> {
    let items = last_picture(world).items.iter();
    items
        .filter_map(|item| {
            if let Item::Label { text, align, .. } = item {
                (text == name).then_some(*align)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_field_over_a_centred_name_is_the_one_over_a_name_at_the_left() {
    let longer_than_its_place = "가".repeat(60);
    let [over_a_centred_name, over_a_name_at_the_left] = [":center", ":start"].map(|align| {
        let list = format!(
            "(scroll (map (lambda (tab)
               (text :name-of (get tab :id) :text-align {align} (get tab :name)))
             (get view :tabs)))"
        );
        let tabs = vec![named_tab(1, "결제")];
        let mut world = described((tabs, ""), [PLAIN_WINDOW, "(row)", &list]);
        let before = places_of_the_words(&world, "결제");

        world.press_and_let_go(command("r"));
        assert_eq!(places_of_the_words(&world, "결제"), []);
        let mut fields = vec![field(&world).unwrap().clone()];
        world.confirm(&longer_than_its_place);
        fields.push(field(&world).unwrap().clone());

        world.press_and_let_go(named(ESCAPE));
        assert_eq!(field(&world), None);
        (before, fields, places_of_the_words(&world, "결제"))
    });

    let (centred, fields, centred_again) = over_a_centred_name;
    assert_eq!(centred, [TextAlign::Center]);
    assert_eq!(centred_again, [TextAlign::Center]);
    assert_eq!(fields[0].selected, "결제");
    assert_eq!(fields[1].before, longer_than_its_place);
    assert_eq!(over_a_name_at_the_left.0, [TextAlign::Start]);
    assert_eq!(fields, over_a_name_at_the_left.1);
}

#[test]
fn a_full_field_takes_no_further_character() {
    for name in ["가".repeat(80), name_of_64_characters_and_1_024_bytes()] {
        let mut world = World::of(vec![named_tab(1, &name)]);
        world.press_and_let_go(command("r"));
        world.press_and_let_go(named(RIGHT));
        assert_eq!(field(&world).unwrap().selected, "");
        world.type_text("a");
        assert_eq!(text_in_the_field(&world), Some(name));
    }
}

#[test]
fn enter_on_a_name_that_was_not_changed_leaves_the_tab_to_the_titles_of_its_agent() {
    let mut world = World::of(vec![named_tab(1, "Fix the login")]);
    world.forget();
    double_click_at(&mut world, row_of_the_list(0));
    assert_eq!(text_in_the_field(&world).as_deref(), Some("Fix the login"));
    world.press_and_let_go(named(ENTER));
    assert_eq!(field(&world), None);
    assert_eq!(names_asked_for(&world), [""; 0]);
    world.tell_the_tabs(vec![named_tab(1, "Write the tests")]);
    assert_eq!(entries(&world)[0].0, "Write the tests");
}

#[test]
fn the_key_to_close_does_nothing_while_a_name_is_edited() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.report(10, World::record());
    world.forget();
    let row = middle_of_the_row(&world, "탭 1, 쉬는 중");
    double_click_at(&mut world, row);
    assert_eq!(text_in_the_field(&world).as_deref(), Some("탭 1"));
    world.press_and_let_go(command("w"));
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(text_in_the_field(&world).as_deref(), Some("탭 1"));
    assert_eq!(world.typed(10), "");
}
