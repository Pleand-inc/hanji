#![cfg(test)]

use std::time::Duration;

use super::world_with_others::{LAPTOP, WorldWithOthers};

const LAPTOP_IS_ATTACHED: &str = "집 맥북에서 보고 있어요";
const TURNS_OF_THE_APP_UNTIL_IT_IS_SHOWN: usize = 2;
const AN_HOUR: Duration = Duration::from_hours(1);

fn is_told_who_is_attached(others: &mut WorldWithOthers, names: &[&str]) {
    others.trust.attached = names.iter().map(|name| others.device(name)).collect();
    others.trust.tell_everything();
    others.steps(TURNS_OF_THE_APP_UNTIL_IT_IS_SHOWN);
}

#[test]
fn an_attached_device_is_named_at_once_and_after_an_hour_and_no_longer_when_it_left() {
    let mut others = WorldWithOthers::of(&[LAPTOP]);
    is_told_who_is_attached(&mut others, &[LAPTOP]);
    assert_eq!(others.world.notice(), Some(LAPTOP_IS_ATTACHED));

    others.time_passes(AN_HOUR);
    assert_eq!(others.world.notice(), Some(LAPTOP_IS_ATTACHED));

    is_told_who_is_attached(&mut others, &[]);
    assert_eq!(others.world.notice(), None);
}
