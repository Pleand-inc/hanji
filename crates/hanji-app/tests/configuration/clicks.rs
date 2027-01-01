#![cfg(test)]

use hanji_configuration::clicks::Clicks;
use hanji_configuration::definitions::Order;
use hanji_configuration::dragging::Beside;
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::layout::Scrolls;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::{Color, Point};
use hanji_configuration::pipe::told::MousePhase;
use hanji_configuration::request::Act;
use hanji_configuration::shapes::LooksPointedAt;
use hanji_lisp::Data;
use hanji_protocol::numbers::TabNumber;

use crate::world::{World, mouse_at, order, part_with};

const DARK: Color = Color {
    red: 0x22,
    green: 0x22,
    blue: 0x22,
    alpha: 255,
};
const LESS_DARK: Color = Color {
    red: 0x33,
    green: 0x33,
    blue: 0x33,
    alpha: 255,
};
const LONGEST: u32 = 500;
const IN_THE_LIST: Point = Point { x: 10.0, y: 35.0 };
const UNDER_THE_SECOND_ROW: Point = Point { x: 10.0, y: 90.0 };

#[test]
fn a_click_on_a_tab_shows_that_tab() {
    let mut world = World::with("");

    world.click(PartName::AgentList, &[2]);

    assert_eq!(world.acts(), vec![Act::ShowTheTab(TabNumber(2))]);
}

#[test]
fn a_click_on_a_node_inside_another_runs_the_inner_command_alone() {
    let mut world = World::with(&part_with(
        "(row :height 20 :on-click '(show 3) (text :on-click '(new-tab) \"새 탭\"))",
    ));

    world.click(PartName::AgentList, &[0]);

    assert_eq!(world.requests().len(), 1);
    assert_eq!(world.acts(), vec![Act::ShowTheNewTab(TabNumber(100))]);
}

fn orders_after_two_clicks_at_once(world: &World) -> Vec<Order> {
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());
    let mut clicks = Clicks::default();
    [
        (MousePhase::Press, 0),
        (MousePhase::Release, 50),
        (MousePhase::Press, 200),
        (MousePhase::Release, 250),
    ]
    .into_iter()
    .filter_map(|told| clicks.take((mouse_at(IN_THE_LIST, told), LONGEST), (&plan, &layout)))
    .collect()
}

fn with_the_tab_3(command: &str) -> Order {
    Order {
        arguments: vec![Data::Integer(3)],
        ..order(command)
    }
}

#[test]
fn a_double_click_runs_both_commands_once() {
    let world = World::with(&part_with(
        "(row :height 20 :on-click '(show 3) :on-double-click '(new-tab))",
    ));

    let orders = orders_after_two_clicks_at_once(&world);

    assert_eq!(orders, [with_the_tab_3("show"), order("new-tab")]);
}

fn labels_read_aloud(world: &World) -> Vec<String> {
    let plan = world.plan();
    let read = plan.read_aloud(&plan.layout(&Scrolls::default()), (1, None));
    read.into_iter()
        .map(|held| held.element.label)
        .filter(|label| !label.is_empty())
        .collect()
}

fn colors_filled_in(shapes: Vec<Shape>) -> Vec<Color> {
    let shapes = shapes.into_iter();
    shapes
        .filter_map(|shape| {
            if let Shape::Fill { color, .. } = shape {
                Some(color)
            } else {
                None
            }
        })
        .collect()
}

fn backgrounds_with(world: &World, pointer: Option<Point>) -> Vec<Color> {
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());
    colors_filled_in(plan.shapes(&layout, (pointer, Color::default())))
}

fn backgrounds_during_a_press_in_the_list(world: &World, pointer: Point) -> Vec<Color> {
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());
    let pressed = plan.takes_the_click_at(&layout, IN_THE_LIST).unwrap().node;
    let pointed_at = LooksPointedAt::WhatIsAtWithAPressOn(pointer, pressed);
    let placed = (layout.placed.as_slice(), None);
    colors_filled_in(plan.shapes_with_a_field(placed, (pointed_at, Color::default())))
}

#[test]
fn a_column_and_a_text_are_read_hovered_and_clicked_as_a_row_is() {
    for (kind, string) in [("column", ""), ("text", "\"a\"")] {
        let part = part_with(&format!(
            "(column ({kind} :height 20 :label \"검색\" :hover-background \"#222222\"
                             :on-click '(new-tab) :on-double-click '(rename-tab 3) {string}))"
        ));
        let world = World::with(&format!(
            "(define-command 'rename-tab (lambda (id) (edit-name id))) {part}"
        ));

        assert_eq!(labels_read_aloud(&world), ["default bar", "검색"], "{kind}");
        assert_eq!(backgrounds_with(&world, None), [], "{kind}");
        let under_the_pointer = backgrounds_with(&world, Some(IN_THE_LIST));
        assert_eq!(under_the_pointer, [DARK], "{kind}");
        let orders = orders_after_two_clicks_at_once(&world);
        assert_eq!(orders, [order("new-tab"), with_the_tab_3("rename-tab")]);
    }
}

#[test]
fn a_row_a_column_and_a_text_have_a_background_while_they_are_pressed() {
    for (kind, string) in [("row", ""), ("column", ""), ("text", "\"a\"")] {
        let world = World::with(&part_with(&format!(
            "(column ({kind} :height 20 :hover-background \"#222222\"
                             :pressed-background \"#333333\" :on-click '(new-tab) {string}))"
        )));

        let under_the_pointer = backgrounds_with(&world, Some(IN_THE_LIST));
        assert_eq!(under_the_pointer, [DARK], "{kind}");
        let pressed = backgrounds_during_a_press_in_the_list(&world, IN_THE_LIST);
        assert_eq!(pressed, [LESS_DARK], "{kind}");
    }
}

#[test]
fn a_pressed_node_shows_it_only_under_the_pointer_and_alone() {
    let world = World::with(&part_with(
        "(column :hover-background \"#222222\" :pressed-background \"#333333\"
                 :on-click '(show 3)
           (text :height 20 :hover-background \"#222222\" :pressed-background \"#333333\"
                 :on-click '(new-tab) \"새 탭\"))",
    ));

    let on_the_text = backgrounds_during_a_press_in_the_list(&world, IN_THE_LIST);
    let on_the_column_alone = backgrounds_during_a_press_in_the_list(&world, UNDER_THE_SECOND_ROW);

    assert_eq!(on_the_text, [DARK, LESS_DARK]);
    assert_eq!(on_the_column_alone, [DARK]);
}

#[test]
fn a_pressed_node_without_a_background_for_that_keeps_the_one_that_it_has() {
    for background in [":hover-background", ":background"] {
        let world = World::with(&part_with(&format!(
            "(column (row :height 20 {background} \"#222222\" :on-click '(new-tab)))"
        )));

        let pressed = backgrounds_during_a_press_in_the_list(&world, IN_THE_LIST);

        assert_eq!(pressed, [DARK], "{background}");
    }
}

#[test]
fn a_row_a_column_and_a_text_take_a_secondary_click_and_a_drag() {
    for (kind, string) in [("row", ""), ("column", ""), ("text", "\"a\"")] {
        let world = World::with(&part_with(&format!(
            "(column ({kind} :height 20 :on-secondary-click '(new-tab) :moves-tab 3 {string})
                     (row :height 20 :moves-tab 1))"
        )));
        let plan = world.plan();
        let layout = plan.layout(&Scrolls::default());

        let command = plan.takes_the_secondary_click_at(&layout, IN_THE_LIST);
        assert_eq!(command, Some(&order("new-tab")), "{kind}");
        let grabbed = plan.grabbed_at(&layout, IN_THE_LIST).unwrap();
        assert_eq!(grabbed.tab, TabNumber(3), "{kind}");
        let mark = plan.mark_of_the(grabbed, (&layout, UNDER_THE_SECOND_ROW));
        let beside = mark.map(|mark| mark.beside);
        assert_eq!(beside, Some(Beside::After(TabNumber(1))), "{kind}");
    }
}

#[test]
fn a_turning_sign_is_read_with_its_label() {
    let world = World::with(&part_with("(turning-sign :label \"작업 중\")"));

    assert_eq!(labels_read_aloud(&world), ["default bar", "작업 중"]);
}

#[test]
fn the_third_of_three_clicks_runs_the_command_for_a_click_again() {
    let world = World::with(&part_with(
        "(row :height 20 :on-click '(show 3) :on-double-click '(new-tab))",
    ));
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());
    let mut clicks = Clicks::default();

    let commands = [0, 400, 800].map(|start| {
        [
            (MousePhase::Press, start),
            (MousePhase::Release, start + 50),
        ]
        .into_iter()
        .filter_map(|told| {
            let mouse = mouse_at(IN_THE_LIST, told);
            clicks.take((mouse, LONGEST), (&plan, &layout))
        })
        .map(|order| order.command)
        .collect::<Vec<String>>()
    });

    assert_eq!(commands, [["show"], ["new-tab"], ["show"]]);
}
