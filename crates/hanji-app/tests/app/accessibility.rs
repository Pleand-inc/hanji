use std::time::{Duration, Instant};

use hanji_app::accessibility::{ActOfAPress, ActsOfPresses, ToldElements};
use hanji_app::others::press::{Chosen, Press};
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::Area;
use hanji_trust::DeviceId;

const CLOSES: ActOfAPress = ActOfAPress::InThePanel(Press::Close);
const GOES_BACK: ActOfAPress = ActOfAPress::InThePanel(Press::GoBack);

fn elements_of(label: &str) -> Vec<Element> {
    vec![Element {
        number: 1,
        list: None,
        area: Area::default(),
        label: label.to_owned(),
        has_a_menu: false,
        kind: ElementKind::Text,
    }]
}

fn acts_of(numbers: &[(u32, ActOfAPress)]) -> ActsOfPresses {
    ActsOfPresses {
        computer: Some(Chosen::ThisComputer),
        of_the_numbers: numbers.to_vec(),
        of_the_menus: Vec::new(),
    }
}

#[test]
fn a_change_within_a_second_is_told_at_the_end_of_it_with_the_last_state() {
    let mut told = ToldElements::default();
    let now = Instant::now();
    let shows = |label| Some(Order::ShowElements(elements_of(label)));
    assert_eq!(
        told.order_for((elements_of("a"), &acts_of(&[])), now),
        shows("a")
    );
    assert_eq!(told.next_change(), None);
    let soon = now + Duration::from_millis(200);
    assert_eq!(
        told.order_for((elements_of("ab"), &acts_of(&[])), soon),
        None
    );
    let end = now + Duration::from_secs(1);
    assert_eq!(told.next_change(), Some(end));
    assert_eq!(
        told.order_for((elements_of("abc"), &acts_of(&[])), end),
        shows("abc")
    );
    assert_eq!(told.next_change(), None);
}

#[test]
fn elements_that_did_not_change_are_not_told_again() {
    let mut told = ToldElements::default();
    let now = Instant::now();
    told.order_for((elements_of("a"), &acts_of(&[(1, CLOSES)])), now);
    let later = now + Duration::from_secs(5);
    assert_eq!(
        told.order_for((elements_of("a"), &acts_of(&[(1, CLOSES)])), later),
        None
    );
    assert_eq!(told.next_change(), None);
}

#[test]
fn a_number_keeps_its_told_act_until_the_next_elements_are_told() {
    let mut told = ToldElements::default();
    let now = Instant::now();
    assert_eq!(told.act_of(1), None);
    told.order_for((elements_of("a"), &acts_of(&[(1, CLOSES)])), now);
    assert_eq!(told.act_of(1), Some(CLOSES));
    assert_eq!(told.act_of(2), None);
    let soon = now + Duration::from_millis(200);
    told.order_for((elements_of("ab"), &acts_of(&[(2, CLOSES)])), soon);
    assert_eq!(told.act_of(1), Some(CLOSES));
    let end = now + Duration::from_secs(1);
    told.order_for((elements_of("ab"), &acts_of(&[(2, CLOSES)])), end);
    assert_eq!(told.act_of(1), None);
    assert_eq!(told.act_of(2), Some(CLOSES));
}

#[test]
fn elements_that_look_the_same_and_do_another_thing_are_told_again() {
    let mut told = ToldElements::default();
    let now = Instant::now();
    told.order_for((elements_of("a"), &acts_of(&[(1, CLOSES)])), now);
    let end = now + Duration::from_secs(1);
    let again = told.order_for((elements_of("a"), &acts_of(&[(1, GOES_BACK)])), end);
    assert_eq!(again, Some(Order::ShowElements(elements_of("a"))));
    assert_eq!(told.act_of(1), Some(GOES_BACK));
}

#[test]
fn elements_that_look_the_same_at_another_computer_are_told_again() {
    let mut told = ToldElements::default();
    let now = Instant::now();
    let here = acts_of(&[(1, CLOSES)]);
    let there = ActsOfPresses {
        computer: Some(Chosen::Another(DeviceId::from_bytes([1; 32]))),
        ..here.clone()
    };
    told.order_for((elements_of("a"), &here), now);
    assert!(told.show(Chosen::ThisComputer));
    let end = now + Duration::from_secs(1);
    let again = told.order_for((elements_of("a"), &there), end);
    assert_eq!(again, Some(Order::ShowElements(elements_of("a"))));
    assert!(!told.show(Chosen::ThisComputer));
}
