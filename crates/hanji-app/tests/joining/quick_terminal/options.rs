#![cfg(test)]

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::Told;
use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge, QuickTerminalOptions};

use super::opened::{hidden, holder_that_starts_the_shell};
use crate::configurations::{save, that_reads_again};
use crate::holder_of_a_test::HolderOfATest;
use crate::world::{World, tabs};

const DEFAULT: QuickTerminalOptions = QuickTerminalOptions {
    place: PlaceAtAnEdge {
        edge: Edge::Top,
        percent: 40.0,
    },
    hides_without_the_keyboard: true,
};
const AT_THE_BOTTOM: &str =
    "(set-options! :quick-terminal-position :bottom :quick-terminal-size 20)";
const STAYS: &str = "(set-options! :quick-terminal-autohide #f)";

fn given(world: &World) -> Vec<QuickTerminalOptions> {
    let orders = world.orders.iter();
    orders
        .filter_map(|order| {
            if let Order::UseTheQuickTerminalOptions(options) = order {
                Some(*options)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_window_gets_the_options_before_it_is_asked_for_a_key() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.write_the_configuration_of_the_user("(bind-key \"global:f5\" 'toggle-quick-terminal)");
    world.start_the_app_again();
    world.begin_the_holder();
    world.settle();

    let place_of = |is_it: fn(&Order) -> bool| world.orders.iter().position(is_it).unwrap();
    let options = place_of(|order| matches!(order, Order::UseTheQuickTerminalOptions(_)));
    let keys = place_of(|order| matches!(order, Order::TakeTheKeysFromEveryApp(_)));
    assert!(options < keys);
    assert_eq!(given(&world), [DEFAULT]);
}

#[test]
fn a_configuration_that_comes_into_force_gives_the_options_that_changed() {
    let mut world = that_reads_again(tabs(1));
    assert_eq!(given(&world), [DEFAULT]);
    world.forget();

    save(&mut world, AT_THE_BOTTOM);
    save(&mut world, &format!("{AT_THE_BOTTOM} (define a 1)"));
    save(&mut world, "(set-options! :quick-terminal-size 9)");
    save(&mut world, STAYS);
    save(&mut world, "");

    let at_the_bottom = QuickTerminalOptions {
        place: PlaceAtAnEdge {
            edge: Edge::Bottom,
            percent: 20.0,
        },
        ..DEFAULT
    };
    let stays = QuickTerminalOptions {
        hides_without_the_keyboard: false,
        ..DEFAULT
    };
    assert_eq!(given(&world), [at_the_bottom, stays, DEFAULT]);
}

#[test]
fn the_app_of_the_quick_terminal_gives_no_options() {
    let mut world = hidden(holder_that_starts_the_shell(), AT_THE_BOTTOM);
    world.tell(Told::OfTheOtherWindow(
        ConfigurationOfAWindow::ReadsTheFilesAgain,
    ));

    assert_eq!(given(&world), []);
}
