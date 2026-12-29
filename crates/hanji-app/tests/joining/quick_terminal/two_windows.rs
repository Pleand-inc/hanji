#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::Told;

use super::opened::{hidden, holder_that_starts_the_shell, show};
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::world::{World, tabs};

const AT_18_POINTS: &str = "(set-options! :font-size 18)";
const READS_AGAIN: &str = "
(define-command 'read-again (lambda () (reload-configuration)))
(bind-key \"cmd+u\" 'read-again)";
const SIZE_OF_THE_DEFAULT: f32 = 14.0;

fn main_window(user: &str) -> World {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(tabs(1)));
    world.write_the_configuration_of_the_user(user);
    world.start_the_app_again();
    world.begin_the_holder();
    world.settle();
    world
}

fn quick_terminal(user: &str) -> World {
    let mut world = hidden(holder_that_starts_the_shell(), user);
    show(&mut world);
    world
}

fn each_window() -> [fn(&str) -> World; 2] {
    [main_window, quick_terminal]
}

fn size_of_the_text(world: &World) -> Option<f32> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::UseFonts(fonts) = order {
            Some(fonts.size)
        } else {
            None
        }
    })
}

fn told_to_the_other(world: &World) -> Vec<ConfigurationOfAWindow> {
    world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::TellTheOtherWindow(configuration) = order {
                Some(*configuration)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_command_that_reads_the_configuration_again_tells_the_other_window() {
    for window in each_window() {
        let mut world = window(READS_AGAIN);
        world.forget();
        world.write_the_configuration_of_the_user(AT_18_POINTS);

        world.press_and_let_go(command("u"));

        assert_eq!(size_of_the_text(&world), Some(18.0));
        assert_eq!(
            told_to_the_other(&world),
            [ConfigurationOfAWindow::ReadsTheFilesAgain]
        );
    }
}

#[test]
fn a_window_reads_the_configuration_again_with_the_other_and_tells_it_nothing() {
    for window in each_window() {
        let mut world = window(READS_AGAIN);
        world.forget();
        world.write_the_configuration_of_the_user(AT_18_POINTS);

        world.tell(Told::OfTheOtherWindow(
            ConfigurationOfAWindow::ReadsTheFilesAgain,
        ));

        assert_eq!(size_of_the_text(&world), Some(18.0));
        assert_eq!(told_to_the_other(&world), []);
    }
}

#[test]
fn the_default_configuration_is_chosen_for_both_windows() {
    for window in each_window() {
        let mut world = window(AT_18_POINTS);
        let chooses = Told::Chosen(MenuItem::UseTheDefaultConfiguration.number());
        for (size, told) in [
            (SIZE_OF_THE_DEFAULT, ConfigurationOfAWindow::IsTheDefault),
            (18.0, ConfigurationOfAWindow::IsThatOfTheFiles),
        ] {
            world.forget();

            world.tell(chooses.clone());

            assert_eq!(size_of_the_text(&world), Some(size));
            assert_eq!(told_to_the_other(&world), [told]);
        }
    }
}

#[test]
fn a_window_follows_the_choice_of_the_other_and_tells_it_nothing() {
    for window in each_window() {
        let mut world = window(AT_18_POINTS);
        for (size, told) in [
            (SIZE_OF_THE_DEFAULT, ConfigurationOfAWindow::IsTheDefault),
            (18.0, ConfigurationOfAWindow::IsThatOfTheFiles),
        ] {
            world.forget();

            world.tell(Told::OfTheOtherWindow(told));

            assert_eq!(size_of_the_text(&world), Some(size));
            assert_eq!(told_to_the_other(&world), []);
        }
    }
}

#[test]
fn a_second_start_with_the_default_configuration_reaches_both_windows() {
    let mut world = main_window(AT_18_POINTS);
    world.forget();

    world.tell(Told::StartedAgain {
        with_the_default_configuration: true,
    });

    assert_eq!(size_of_the_text(&world), Some(SIZE_OF_THE_DEFAULT));
    assert_eq!(
        told_to_the_other(&world),
        [ConfigurationOfAWindow::IsTheDefault]
    );
}
