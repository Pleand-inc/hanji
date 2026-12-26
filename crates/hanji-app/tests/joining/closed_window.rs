#![cfg(test)]

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::Told;
use hanji_protocol::terminal::{Status, StatusRecord};

use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tabs};

#[test]
fn a_closed_window_opens_again_from_the_dock_with_its_tabs_and_what_the_agent_wrote() {
    let mut world = World::of(tabs(2));
    world.show(10, &["before"]);
    world.report(
        10,
        StatusRecord {
            status: Status::Working,
            ..World::record()
        },
    );
    let labels = |world: &World| world.labels().into_iter().map(str::to_owned).collect();
    let before: Vec<String> = labels(&world);
    world.forget();
    world.change_the_window(|window| window.is_visible = false);
    world.tell(Told::TheWindowWasClosed);
    assert_eq!(labels(&world), before);
    world.show(10, &["written meanwhile"]);
    world.tell(Told::StartedAgain {
        with_the_default_configuration: false,
    });
    assert!(world.has_told(&Order::Act(Act::ShowTheWindow)));
    world.change_the_window(|window| window.is_visible = true);
    assert_eq!(labels(&world), before);
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.rows_shown(0)[0], "written meanwhile");
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(world.holder.count_of_the_attached, 1);
}
