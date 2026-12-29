#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::PlaceName;

use crate::components::drawn::{Drawn, NAME_OF_THE_EXAMPLE, area, color, drawn_in, plan_in};
use crate::world::shipped_with_more;

fn regions_with(first_tab: &str) -> Vec<Drawn> {
    let example = format!(
        "(define-window-example \"{NAME_OF_THE_EXAMPLE}\"
           (table :tabs (list {first_tab} (table :name \"결제\"))))"
    );
    let shipped = shipped_with_more("examples.scm", &example);
    let plan = plan_in(&shipped, NAME_OF_THE_EXAMPLE, Appearance::Light);
    let drawn = drawn_in(&plan).into_iter();
    drawn.filter(|drawn| drawn.node.place().is_some()).collect()
}

#[test]
fn the_list_stands_at_the_left_of_the_agent_terminal() {
    let regions = regions_with("(table :name \"로그인\")");

    let [list, agent] = regions.as_slice() else {
        panic!("{regions:?}");
    };
    assert_eq!(list.node.place(), Some(PlaceName::AgentList));
    assert_eq!(list.area, area((0.0, 0.0), (240.0, 800.0)));
    assert_eq!(list.node.style.background, Some(color(0xf3_f3f5)));
    assert_eq!(list.node.style.borders.right, Some(color(0xcf_cfd6)));
    assert_eq!(agent.node.place(), Some(PlaceName::AgentTerminal));
    assert_eq!(agent.area, area((240.0, 0.0), (960.0, 800.0)));
}

#[test]
fn an_open_drawer_takes_two_fifths_under_the_agent_terminal() {
    let regions = regions_with("(table :name \"로그인\" :drawer #t)");

    let [_, agent, drawer] = regions.as_slice() else {
        panic!("{regions:?}");
    };
    assert_eq!(agent.area, area((240.0, 0.0), (960.0, 480.0)));
    assert_eq!(drawer.node.place(), Some(PlaceName::Drawer));
    assert_eq!(drawer.area, area((240.0, 480.0), (960.0, 320.0)));
    assert_eq!(drawer.node.style.borders.top, Some(color(0xcf_cfd6)));
}
