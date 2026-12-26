#![cfg(test)]

use hanji_configuration::pipe::shape::{Area, Size};
use hanji_protocol::drawer_rows::rows_beside_an_open_drawer;
use hanji_protocol::tabs::Tab;

use crate::holder_of_a_test::HolderOfATest;
use crate::world::{ROWS, World, tab, with_a_drawer};

const HEIGHT_ABOVE_THE_TERMINALS: f32 = 30.0;

fn window_with_the_drawer(height: &str) -> String {
    format!(
        "(column (tab-bar :height 30)
           (row :grow 1 (agent-list :width 200)
             (column :grow 1 (agent-terminal :grow 1) (drawer :height {height}))))"
    )
}

fn with_the_window(tab: Tab, (window, size): (&str, Size)) -> World {
    let mut world = World::with_the_window(HolderOfATest::with(vec![tab]), window);
    world.change_the_window(|state| state.size = size);
    world
}

fn window_of(width: f32, height: f32) -> Size {
    Size { width, height }
}

fn whole_rows(area: Area) -> u16 {
    (0..u16::MAX)
        .find(|rows| f32::from(*rows + 1) * 20.0 > area.height)
        .unwrap()
}

fn rows_of_the_terminals(world: &World) -> Vec<u16> {
    let terminals = &world.session.app.scene.terminals;
    terminals
        .iter()
        .map(|shown| whole_rows(shown.area))
        .collect()
}

fn rows_with_the_drawer(height: &str, rows_of_the_tab: u16) -> Vec<u16> {
    let window = window_with_the_drawer(height);
    let height = HEIGHT_ABOVE_THE_TERMINALS + f32::from(rows_of_the_tab) * 20.0;
    let world = with_the_window(with_a_drawer(tab(1)), (&window, window_of(800.0, height)));
    rows_of_the_terminals(&world)
}

#[test]
fn the_drawer_has_the_lowest_whole_rows_of_the_tab() {
    assert_eq!(rows_with_the_drawer("(percent 50)", 41), [21, 20]);
    assert_eq!(rows_with_the_drawer("(percent 1)", 40), [35, 5]);
    assert_eq!(rows_with_the_drawer("(percent 40)", 50), [30, 20]);
    let shared = rows_beside_an_open_drawer(ROWS);
    let world = World::of(vec![with_a_drawer(tab(1))]);
    let expected = [shared.of_the_agent, shared.of_the_drawer];
    assert_eq!(rows_of_the_terminals(&world), expected);
}

#[test]
fn a_closed_drawer_leaves_the_agent_every_row() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.tell_the_tabs(vec![Tab {
        drawer_is_open: false,
        ..with_a_drawer(tab(1))
    }]);
    assert_eq!(rows_of_the_terminals(&world), [ROWS]);
}

#[test]
fn the_nodes_beside_the_agent_terminal_leave_it_20_columns() {
    let cases = [
        (
            "(row (agent-list :width 800) (agent-terminal :grow 1))",
            600.0,
        ),
        (
            "(row (agent-list :width 600) (agent-terminal :grow 1) (tab-bar :width 200))",
            450.0,
        ),
    ];
    for (window, x) in cases {
        let world = with_the_window(tab(1), (window, window_of(800.0, 600.0)));
        let area = world.area_of_the_terminal(0);
        assert_eq!((area.x, area.width), (x, 200.0));
    }
}

#[test]
fn what_a_size_leaves_over_goes_to_each_child_with_a_share() {
    let window = "(row (agent-list :width 200 :grow 1) (agent-terminal :grow 1))";
    let world = with_the_window(tab(1), (window, window_of(1_000.0, 600.0)));
    let area = world.area_of_the_terminal(0);
    assert_eq!((area.x, area.width), (600.0, 400.0));
}

#[test]
fn the_drawer_leaves_the_agent_terminal_5_rows_or_half_of_a_low_tab() {
    assert_eq!(rows_with_the_drawer("(percent 100)", 28), [5, 23]);
    assert_eq!(rows_with_the_drawer("(percent 100)", 8), [4, 4]);
}

#[test]
fn the_nodes_above_the_agent_terminal_leave_it_5_rows() {
    let window = "(column (tab-bar :height 600) (agent-terminal :grow 1))";
    let world = with_the_window(tab(1), (window, window_of(800.0, 600.0)));
    let area = world.area_of_the_terminal(0);
    assert_eq!((area.y, area.height), (500.0, 100.0));
}

#[test]
fn large_text_gives_the_terminals_the_whole_window() {
    let small = window_of(480.0, 320.0);
    let of_72_points = Size {
        width: 43.0,
        height: 86.0,
    };
    let window = window_with_the_drawer("(percent 40)");
    let mut world =
        World::with_the_window(HolderOfATest::with(vec![with_a_drawer(tab(1))]), &window);
    world.cell_of_the_font = of_72_points;
    world.change_the_window(|state| {
        state.size = small;
        state.scale = 1.0;
    });
    for place in [0, 1] {
        let area = world.area_of_the_terminal(place);
        assert_eq!((area.x, area.width), (0.0, 480.0));
    }
    world.tell_the_tabs(vec![tab(1)]);
    assert_eq!(world.area_of_the_terminal(0), Area::at_the_origin(small));
}
