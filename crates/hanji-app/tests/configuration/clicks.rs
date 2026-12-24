#![cfg(test)]

use hanji_app::configuration::clicks::Clicks;
use hanji_app::configuration::definitions::Order;
use hanji_app::configuration::layout::Scrolls;
use hanji_app::configuration::names::PartName;
use hanji_app::configuration::request::Act;
use hanji_app::drawing::scene::Shape;
use hanji_app::pipe::shape::{Color, Point};
use hanji_app::pipe::told::MousePhase;
use hanji_lisp::Data;
use hanji_protocol::numbers::TabNumber;

use crate::world::{World, mouse_at, order, part_with};

const DARK: Color = Color {
    red: 0x22,
    green: 0x22,
    blue: 0x22,
    alpha: 255,
};
const LONGEST: u32 = 500;
const IN_THE_LIST: Point = Point { x: 10.0, y: 35.0 };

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

fn backgrounds_with(world: &World, pointer: Option<Point>) -> Vec<Color> {
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());
    let shapes = plan
        .shapes(&layout, (pointer, Color::default()))
        .into_iter();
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
