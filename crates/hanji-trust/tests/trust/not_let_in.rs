#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, holds_a_group, lets_in,
    turns_it_on,
};
use hanji_trust::{Answer, Way};

const NOW: u64 = START + DAY;

#[test]
fn no_rank_no_entry_of_another_computer_and_no_entry_of_another_device_lets_a_member_in() {
    let own = Device::new(1, "집 맥북");
    let elsewhere = Device::new(2, "지수의 맥");
    let administrator = Device::new(3, "관리자 맥");
    let let_in_elsewhere = Device::new(4, "하나의 맥");
    let let_in_here = Device::new(5, "민수의 맥");
    let joined_later = Device::new(6, "새 맥");
    let mut organisation = Group::organisation(&own);
    organisation.takes(&own)(START + 1, approve(&elsewhere));
    organisation.takes(&own)(START + 2, approve_as_administrator(&administrator));
    organisation.takes(&own)(START + 3, approve(&let_in_elsewhere));
    organisation.takes(&own)(START + 4, approve(&let_in_here));
    let [mut trust, of_the_other] =
        [(&own, &let_in_here), (&elsewhere, &let_in_elsewhere)].map(|(computer, device)| {
            let open = turns_it_on(&holds_a_group(computer, &organisation), computer);
            lets_in(&open, computer, device)
        });
    trust.take(
        vec![organisation.takes(&own)(NOW, approve(&joined_later))],
        NOW,
    );

    let way = |device: &Device| Way {
        group: organisation.id,
        device: device.id(),
    };
    assert_eq!(
        of_the_other.answer_to(way(&let_in_elsewhere), NOW),
        Answer::Open
    );
    assert_eq!(trust.answer_to(way(&let_in_here), NOW), Answer::Open);
    for device in [&administrator, &let_in_elsewhere, &joined_later] {
        assert_eq!(trust.answer_to(way(device), NOW), Answer::NotLetIn);
    }
}
