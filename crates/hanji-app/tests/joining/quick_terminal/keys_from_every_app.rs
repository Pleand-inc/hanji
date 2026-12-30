#![cfg(test)]

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::{Key, KeysNotTaken, Modifier, Told};

use super::opened::{hidden, holder_that_starts_the_shell, shown_with};
use crate::configurations::{save, that_reads_again};
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{command, letter, with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tabs};

const ENTER: &str = "global:ctrl+opt+enter";
const F5: &str = "global:f5";
const OF_ANOTHER_PROGRAM: &str = "다른 프로그램이 이 키를 쓰고 있어요. 다른 키로 바꿔 주세요: ";
#[cfg(not(windows))]
const WITHOUT_USE: &str = "맥에서는 이 키를 시스템 설정의 키보드 단축키 → 서비스에서 정해 주세요: ";
#[cfg(windows)]
const WITHOUT_USE: &str = "이 키로는 빠른 터미널을 열 수 없어요. 다른 키로 바꿔 주세요: ";
const A_MINUTE: u64 = 60_000;
const DEFINED_ANEW: &str = "
(define-command 'toggle-quick-terminal (lambda () (open-tab)))
(bind-key \"global:ctrl+opt+t\" 'toggle-quick-terminal)";

fn bind(key: &str) -> String {
    format!("(bind-key \"{key}\" 'toggle-quick-terminal)")
}

fn that_binds(configuration: &str) -> World {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.write_the_configuration_of_the_user(configuration);
    world.start_the_app_again();
    world.begin_the_holder();
    world.settle();
    world
}

fn asked_for(world: &World) -> Vec<Vec<String>> {
    let orders = world.orders.iter();
    orders
        .filter_map(|order| {
            if let Order::TakeTheKeysFromEveryApp(keys) = order {
                Some(keys.iter().map(|key| key.written.clone()).collect())
            } else {
                None
            }
        })
        .collect()
}

fn count_of_the_toggles(world: &World) -> usize {
    let toggle = Order::Act(Act::ShowOrHideTheQuickTerminal);
    world
        .orders
        .iter()
        .filter(|order| **order == toggle)
        .count()
}

fn control_option_t() -> Key {
    with(letter("t"), &[Modifier::Control, Modifier::Option])
}

fn refuse(world: &mut World, (of_other_programs, without_use): (&[&str], &[&str])) {
    let owned = |keys: &[&str]| keys.iter().map(|key| (*key).to_owned()).collect();
    world.tell(Told::TheKeysNotTaken(KeysNotTaken {
        of_other_programs: owned(of_other_programs),
        without_use: owned(without_use),
    }));
}

#[test]
fn the_window_is_asked_for_the_keys_of_the_configuration_in_force() {
    let mut world = that_reads_again(tabs(1));
    assert_eq!(asked_for(&world), [[""; 0]; 0]);
    world.forget();

    save(&mut world, &bind(ENTER));
    save(&mut world, &bind(ENTER));
    save(&mut world, "(bind-key");
    save(&mut world, &format!("{} {}", bind(F5), bind(ENTER)));
    save(&mut world, "");
    save(&mut world, "");

    assert_eq!(asked_for(&world), [vec![ENTER], vec![F5, ENTER], vec![]]);
}

#[test]
fn a_start_asks_for_the_key_of_the_files_and_for_none_without_one() {
    assert_eq!(asked_for(&that_binds(&bind(ENTER))), [[ENTER]]);
    assert_eq!(asked_for(&that_binds(&bind("cmd+k"))), [[""; 0]; 0]);
    let shipped = World::as_shipped(HolderOfATest::with(tabs(1)));
    assert_eq!(asked_for(&shipped), [[""; 0]; 0]);
}

#[test]
fn the_app_of_the_quick_terminal_asks_for_no_key() {
    let mut world = hidden(holder_that_starts_the_shell(), &bind(ENTER));
    world.tell(Told::OfTheOtherWindow(
        ConfigurationOfAWindow::ReadsTheFilesAgain,
    ));

    assert_eq!(asked_for(&world), [[""; 0]; 0]);
}

#[test]
fn a_press_that_reaches_a_window_runs_no_function_of_the_configuration() {
    for window_with in [that_binds, shown_with] {
        let mut world = window_with(DEFINED_ANEW);
        world.forget();

        world.press_and_let_go(control_option_t());

        assert_eq!(count_of_the_toggles(&world), 1);
        assert_eq!(changes(&world), NO_CHANGE);
        assert_eq!(world.notice(), None);
    }
}

#[test]
fn a_press_that_reaches_a_window_waits_for_no_command() {
    let mut world = that_binds(&bind("global:ctrl+opt+t"));
    world.press_and_let_go(command("t"));
    world.orders.clear();

    world.press_and_let_go(control_option_t());

    assert_eq!(count_of_the_toggles(&world), 1);
}

fn main_window_with(configuration: &str) -> World {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(tabs(1)));
    world.write_the_configuration_of_the_user(configuration);
    world.start_the_app_again();
    world.begin_the_holder();
    world.settle();
    world
}

#[test]
fn a_key_of_hanji_alone_shows_or_hides_it_from_both_windows() {
    for window_with in [main_window_with, shown_with] {
        let mut world = window_with(&bind("cmd+k"));
        world.forget();

        world.press_and_let_go(command("k"));

        assert_eq!(count_of_the_toggles(&world), 1);
        assert_eq!(world.notice(), None);
    }
}

#[test]
fn a_key_that_was_not_taken_is_told_as_it_is_written_for_as_long_as_that_lasts() {
    for (refused, sentence) in [
        (
            (&["global:opt+ctrl+enter"][..], &[][..]),
            OF_ANOTHER_PROGRAM,
        ),
        ((&[][..], &["global:cmd+opt+k"][..]), WITHOUT_USE),
    ] {
        let mut world = that_binds(&bind(ENTER));
        refuse(&mut world, refused);
        world.wait(A_MINUTE);

        let (of_other_programs, without_use) = refused;
        let key = of_other_programs.iter().chain(without_use).next().unwrap();
        assert_eq!(world.notice(), Some(format!("{sentence}{key}").as_str()));

        refuse(&mut world, (&[], &[]));
        assert_eq!(world.notice(), None);
    }
}

#[test]
fn two_keys_of_one_reason_stand_in_one_notice() {
    let mut world = that_binds(&bind(ENTER));

    refuse(&mut world, (&[ENTER, F5], &[]));

    let both = format!("{OF_ANOTHER_PROGRAM}{ENTER}, {F5}");
    assert_eq!(world.notice(), Some(both.as_str()));
}

#[test]
fn a_notice_that_was_clicked_away_comes_again_for_another_key_alone() {
    let mut world = that_binds(&bind(ENTER));
    refuse(&mut world, (&[ENTER], &[]));
    world.click_the_notice();

    refuse(&mut world, (&[ENTER], &[]));
    assert_eq!(world.notice(), None);

    refuse(&mut world, (&[F5], &[]));
    let of_the_other_key = format!("{OF_ANOTHER_PROGRAM}{F5}");
    assert_eq!(world.notice(), Some(of_the_other_key.as_str()));
}
