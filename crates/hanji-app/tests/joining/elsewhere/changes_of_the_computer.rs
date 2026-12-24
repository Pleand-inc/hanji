#![cfg(test)]

use std::thread::sleep;
use std::time::{Duration, Instant};

use hanji_app::others::press::Chosen;
use hanji_protocol::trust::{ChangeOfTheComputer, FromApp};

use super::world_with_others::{AT_WORK, WorldWithOthers};

const LONGER_THAN_THE_SHORTEST_SLEEP: Duration = Duration::from_millis(1_200);

const AN_HOUR: Duration = Duration::from_hours(1);
const LONGEST_WAIT: Duration = Duration::from_mins(1);
const LONGER_THAN_A_CHANGE_OF_THE_NETWORK_IS_PASSED_OVER: Duration = Duration::from_secs(11);
const ATTEMPTS_UNTIL_THE_WAIT_IS_LONGEST: usize = 9;
const JUST_CUT: &str = "회사 맥과 방금 연결이 끊겼어요. 다시 연결하고 있어요";

fn heard_of(others: &WorldWithOthers, change: ChangeOfTheComputer) -> bool {
    let told = FromApp::ChangeOfTheComputer(change);
    others.trust.heard.contains(&told)
}

fn attached() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others
}

#[test]
fn a_computer_that_wakes_takes_the_old_channel_as_cut_and_opens_another() {
    let mut others = attached();
    others.this_computer_sleeps_for(AN_HOUR);
    others.wait_until("another channel", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 2
            && !others.world.session.app.scene.terminals[0].is_lost
    });
    assert!(heard_of(&others, ChangeOfTheComputer::ItWoke));
    assert!(others.shows(AT_WORK));
}

#[test]
fn a_turn_that_takes_longer_than_a_second_is_no_sleep_of_the_computer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let at_work = Chosen::Another(others.device(AT_WORK));
    others.world.session.choose_the_computer(at_work);
    others.wait_until("the other computer", |others| others.shows(AT_WORK));
    others.world.now = Instant::now();
    sleep(LONGER_THAN_THE_SHORTEST_SLEEP);
    others.world.turn();
    others.steps(2);
    assert!(!heard_of(&others, ChangeOfTheComputer::ItWoke));
}

fn waits_longest_for_the_next_attempt(others: &mut WorldWithOthers) {
    others.relay.is_away = true;
    others.cut_every_connection();
    others.wait_for_the_notice(JUST_CUT);
    for _ in 0..ATTEMPTS_UNTIL_THE_WAIT_IS_LONGEST {
        let before = others.relay.count_of_the_guests;
        others.time_passes(LONGEST_WAIT);
        others.wait_until("another attempt", |others| {
            others.relay.count_of_the_guests > before
        });
        others.steps(50);
    }
    others.time_passes(LONGER_THAN_A_CHANGE_OF_THE_NETWORK_IS_PASSED_OVER);
}

#[test]
fn another_network_or_the_button_starts_an_attempt_that_would_have_waited() {
    let network: fn(&mut WorldWithOthers) = WorldWithOthers::the_network_changes;
    let button: fn(&mut WorldWithOthers) = |others| {
        others.open_the_list();
        others.press_beside(AT_WORK, "지금 다시 연결");
    };
    for (change, told) in [
        (
            network,
            FromApp::ChangeOfTheComputer(ChangeOfTheComputer::TheNetworkChanged),
        ),
        (button, FromApp::ConnectAgain),
    ] {
        let mut others = attached();
        waits_longest_for_the_next_attempt(&mut others);
        let before = others.relay.count_of_the_guests;
        others.steps(100);
        assert_eq!(others.relay.count_of_the_guests, before);
        others.relay.is_away = false;
        change(&mut others);
        others.wait_until("the attempt at once", |others| {
            others.relay.count_of_the_guests > before
        });
        assert!(others.trust.heard.contains(&told));
        others.wait_until("the channel again", |others| {
            !others.world.session.app.scene.terminals[0].is_lost
        });
        assert_eq!(others.world.notice(), None);
    }
}
