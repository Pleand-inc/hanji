#![cfg(test)]

use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_protocol::answer::Records;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::screen::{Modes, MouseReports};

use crate::drawn::{
    LIST_THAT_MARKS_THE_SHOWN_TAB, MARKED, PLAIN_WINDOW, UNMARKED, area, described, fills_of,
    labels, last_picture,
};
use crate::holder_of_a_test::HolderOfATest;
use crate::lists::click_at;
use crate::names::field;
use crate::pressed_keys::command;
use crate::world::{ROWS, World, no_modes, row_of, row_of_the_list, tabs};

const NAMES_IN_A_ROW: &str = "
(row (map (lambda (tab) (text :width 100 :name-of (get tab :id) (get tab :name)))
          (get view :tabs)))";
const NAMES_IN_A_COLUMN: &str = "
(column (map (lambda (tab) (text :height 20 :name-of (get tab :id) (get tab :name)))
             (get view :tabs)))";
const EACH_NAME_TWICE: &str = "
(column (map (lambda (tab)
               (row :height 15
                 (text :width 90 :size 12 :name-of (get tab :id) (get tab :name))
                 (text :width 90 :size 12 :name-of (get tab :id) (get tab :name))))
             (get view :tabs)))";
const NO_NAME: &str = "(row (text \"목록\"))";
const EDITED: &str = "탭 2";
const TOP_OF_THE_LIST: f32 = 30.0;
const NOT_SAVED: &str = "탭을 저장하지 못하고 있어요. 디스크의 남은 공간을 확인해 주세요";

type Texts = Vec<(Area, String)>;

fn in_the_window(x: f32) -> Point {
    Point { x, y: 100.0 }
}

fn areas(elements: &[Element]) -> Vec<Area> {
    elements.iter().map(|element| element.area).collect()
}

fn texts(world: &World) -> Texts {
    let labels = labels(last_picture(world)).into_iter();
    labels.map(|(area, text)| (area, text.to_owned())).collect()
}

fn areas_of_the_edited(texts: &Texts) -> Vec<Area> {
    let names = texts.iter().filter(|(_, text)| text == EDITED);
    names.map(|(area, _)| *area).collect()
}

fn that_edits_a_name([tab_bar, agent_list]: [&str; 2]) -> (World, Texts) {
    let mut world = described((tabs(2), ""), [PLAIN_WINDOW, tab_bar, agent_list]);
    world.press_and_let_go(command("2"));
    world.show(20, &["word"]);
    let before = texts(&world);
    let places = areas(world.elements());
    world.press_and_let_go(command("r"));
    assert_eq!(areas(world.elements()), places);
    (world, before)
}

fn expect_the_field_in_the_place_of(first: Area, (world, before): (&World, &Texts)) {
    let field = field(world).unwrap();
    assert_eq!(field.area, first);
    let mut others = before.clone();
    others.retain(|(area, _)| *area != first);
    assert_eq!(others.len(), before.len() - 1);
    assert_eq!(texts(world), others);
}

#[test]
fn a_click_where_a_child_was_cut_off_is_for_the_node_that_is_seen_there() {
    let with_the_other_node = |other: &str| {
        let window = format!(
            "(row (row :width 300
                    (row :width 200 :on-click '(show 1))
                    (row :width 200 :on-click '(show 2)))
                  (row :width 100 {other})
                  (agent-terminal :grow 1))"
        );
        World::with_the_window(HolderOfATest::with(tabs(3)), &window)
    };
    for (other, shown) in [("", 1), (":on-click '(show 3)", 3)] {
        let mut world = with_the_other_node(other);
        world.click(1, (in_the_window(350.0), &[]));
        assert_eq!(world.shown_tab(), Some(shown), "{other}");
        world.click(1, (in_the_window(250.0), &[]));
        assert_eq!(world.shown_tab(), Some(2), "{other}");
    }
}

#[test]
fn a_second_click_edits_the_name_after_the_first_one_changed_the_row() {
    let parts = [PLAIN_WINDOW, "(row)", LIST_THAT_MARKS_THE_SHOWN_TAB];
    let mut world = described((tabs(3), ""), parts);
    let row = area((0.0, 50.0), (200.0, 20.0));
    assert_eq!(fills_of(last_picture(&world), row), [UNMARKED]);
    click_at(&mut world, (row_of_the_list(1), 1_000));
    world.show(20, &["word"]);
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(fills_of(last_picture(&world), row), [MARKED]);
    assert_eq!(field(&world), None);
    click_at(&mut world, (row_of_the_list(1), 1_400));
    assert_eq!(field(&world).unwrap().selected, EDITED);
}

#[test]
fn the_field_takes_the_rectangle_of_the_name_in_the_list_before_that_in_the_tab_bar() {
    let (world, before) = that_edits_a_name([NAMES_IN_A_ROW, NAMES_IN_A_COLUMN]);
    let names = areas_of_the_edited(&before);
    let (in_the_list, in_the_tab_bar): (Vec<Area>, Vec<Area>) =
        names.iter().partition(|area| area.y >= TOP_OF_THE_LIST);
    assert_eq!((in_the_list.len(), in_the_tab_bar.len()), (1, 1));
    expect_the_field_in_the_place_of(in_the_list[0], (&world, &before));
}

#[test]
fn the_field_stands_in_the_tab_bar_when_the_list_shows_no_name() {
    let (world, before) = that_edits_a_name([NAMES_IN_A_ROW, NO_NAME]);
    let names = areas_of_the_edited(&before);
    assert_eq!(names.len(), 1);
    assert!(names[0].y < TOP_OF_THE_LIST);
    expect_the_field_in_the_place_of(names[0], (&world, &before));
}

#[test]
fn the_field_stands_in_the_first_of_two_texts_and_the_second_keeps_the_name() {
    for parts in [["(row)", EACH_NAME_TWICE], [EACH_NAME_TWICE, NO_NAME]] {
        let (mut world, before) = that_edits_a_name(parts);
        let names = areas_of_the_edited(&before);
        assert_eq!(names.len(), 2);
        assert!(names[0].x < names[1].x);
        expect_the_field_in_the_place_of(names[0], (&world, &before));
        world.type_text("ab");
        assert_eq!(field(&world).unwrap().before, "ab");
        expect_the_field_in_the_place_of(names[0], (&world, &before));
        assert_eq!(areas_of_the_edited(&texts(&world)), [names[1]]);
    }
}

#[test]
fn a_click_on_a_lasting_notice_shows_what_lay_below_and_does_not_reach_its_program() {
    let mut world = World::of(tabs(1));
    world.modes = Modes {
        mouse: MouseReports::Presses,
        ..no_modes()
    };
    world.show_rows(10, vec![row_of("last"); usize::from(ROWS)]);
    let before = last_picture(&world).items.clone();
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    world.forget_the_messages();
    assert_eq!(world.notice(), Some(NOT_SAVED));
    let area = world.area_of_the_notice().unwrap();
    let in_the_box = Point {
        x: area.x + 5.0,
        y: area.y + 15.0,
    };
    world.click(1, (in_the_box, &[]));
    assert_eq!(world.notice(), None);
    assert_eq!(last_picture(&world).items, before);
    assert_eq!(world.typed(10), "");
    world.click(1, (in_the_box, &[]));
    assert_ne!(world.typed(10), "");
}
