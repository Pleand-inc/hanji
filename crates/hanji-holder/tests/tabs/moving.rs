#![cfg(test)]

use hanji_holder::tabs::{Reaction, Saving};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::TabChange;

use crate::holder::{Holder, outcome_in, refused};

fn moves(holder: &mut Holder, tab: TabNumber, place_from_1: u32) -> Reaction {
    holder.asks(TabChange::Move { tab, place_from_1 })
}

#[test]
fn the_last_tab_moves_to_the_front() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B", "C"]);
    let reaction = moves(&mut holder, numbers[2], 1);
    assert_eq!(outcome_in(&reaction), Outcome::Accepted);
    assert!(reaction.list_changed);
    assert_eq!(reaction.acts, []);
    assert_eq!(reaction.saving, Some(Saving::BeforeTheAnswers));
    assert_eq!(holder.names(), ["C", "A", "B"]);
}

#[test]
fn a_tab_moves_towards_the_end() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B", "C", "D"]);
    moves(&mut holder, numbers[0], 3);
    assert_eq!(holder.names(), ["B", "C", "A", "D"]);
    moves(&mut holder, numbers[0], 4);
    assert_eq!(holder.names(), ["B", "C", "D", "A"]);
}

#[test]
fn a_moved_tab_keeps_all_that_it_has() {
    let (mut holder, numbers) = Holder::with_tabs_named(&["A", "로그인"]);
    holder.opens_the_drawer(numbers[1]);
    let before = holder.tab(numbers[1]);
    moves(&mut holder, numbers[1], 1);
    assert_eq!(holder.tabs.list()[0], before);
}

#[test]
fn a_place_that_does_not_exist_is_refused() {
    for place in [0, 4, 5, u32::MAX] {
        let (mut holder, numbers) = Holder::with_tabs_named(&["A", "B", "C"]);
        let reaction = moves(&mut holder, numbers[0], place);
        assert_eq!(outcome_in(&reaction), refused(Refusal::NoSuchPlace));
        assert_eq!(holder.names(), ["A", "B", "C"]);
    }
}
