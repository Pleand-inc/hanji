#![cfg(test)]

use crate::world::{content_of, data_in, two_computers};
use hanji_channel::{Allowance, Channel, FramesOnTheWay, Pace};
use std::collections::VecDeque;

const ALONE: FramesOnTheWay = FramesOnTheWay {
    of_the_channel: 0,
    of_every_channel: 0,
    channels: 1,
};

#[test]
fn a_connection_sends_at_most_a_hundred_frames_in_a_second() {
    let mut pace = Pace::of_a_new_connection();
    for _ in 0..100 {
        assert_eq!(pace.allowance(ALONE, 5_000), Some(Allowance::EveryFrame));
        pace.sent(5_000);
    }
    assert_eq!(pace.allowance(ALONE, 5_999), None);
    assert_eq!(pace.allows_the_next_at(), 6_000);
    assert_eq!(pace.allowance(ALONE, 6_000), Some(Allowance::EveryFrame));
    assert_eq!(pace.allows_the_next_at(), 0);
}

#[test]
fn a_connection_with_a_hundred_frames_on_the_way_sends_acknowledgements_alone() {
    let mut pace = Pace::of_a_new_connection();
    let mut allowance = |of_the_channel, of_every_channel, channels| {
        let frames = FramesOnTheWay {
            of_the_channel,
            of_every_channel,
            channels,
        };
        pace.allowance(frames, 0)
    };
    let (every, alone) = (
        Some(Allowance::EveryFrame),
        Some(Allowance::AcknowledgementsAlone),
    );
    assert_eq!(allowance(99, 99, 1), every);
    assert_eq!(allowance(100, 100, 1), alone);
    assert_eq!(allowance(0, 100, 2), alone);
    assert_eq!(allowance(49, 60, 2), every);
    assert_eq!(allowance(50, 60, 2), alone);
    assert_eq!(allowance(0, 60, 1_000), every);
}

struct Attached {
    holder: Channel,
    viewer: Channel,
    received: usize,
}

struct Connection {
    pace: Pace,
    sent_at: VecDeque<u64>,
}

impl Connection {
    fn sends_a_frame(&mut self, attached: &mut [Attached], (turn, now): (usize, u64)) -> bool {
        let frames = FramesOnTheWay {
            of_the_channel: attached[turn].holder.frames_on_the_way(),
            of_every_channel: attached
                .iter()
                .map(|one| one.holder.frames_on_the_way())
                .sum(),
            channels: attached.len(),
        };
        let Some(allowance) = self.pace.allowance(frames, now) else {
            return false;
        };
        let one = &mut attached[turn];
        let Some(frame) = one.holder.next_frame(allowance, now).unwrap() else {
            return false;
        };
        self.pace.sent(now);
        self.sent_at.push_back(now);
        let bytes = data_in(&one.viewer.receive(&content_of(&frame), now));
        one.viewer.handled(bytes.len(), now);
        one.received += bytes.len();
        true
    }

    fn frames_in_the_last_second(&mut self, now: u64) -> usize {
        while self.sent_at.front().is_some_and(|at| at + 1_000 <= now) {
            self.sent_at.pop_front();
        }
        self.sent_at.len()
    }
}

#[test]
fn sixteen_viewers_share_a_connection_that_stays_below_its_bound() {
    let computers = two_computers();
    let mut attached = (0..16)
        .map(|_| {
            let (viewer, holder) = computers.open(0);
            Attached {
                holder,
                viewer,
                received: 0,
            }
        })
        .collect::<Vec<_>>();
    let mut connection = Connection {
        pace: Pace::of_a_new_connection(),
        sent_at: VecDeque::new(),
    };
    let mut last_turn = 0;
    for now in (0..20_000).step_by(10) {
        for one in &mut attached {
            one.holder.write(&[b'x'; 100]);
        }
        let after_the_last_one = last_turn + 1;
        for further in 0..attached.len() {
            let turn = (after_the_last_one + further) % attached.len();
            if connection.sends_a_frame(&mut attached, (turn, now)) {
                last_turn = turn;
            }
        }
        assert!(connection.frames_in_the_last_second(now) <= 100, "at {now}");
        for one in &mut attached {
            while let Some(frame) = one
                .viewer
                .next_frame(Allowance::AcknowledgementsAlone, now)
                .unwrap()
            {
                one.holder.receive(&content_of(&frame), now);
            }
        }
    }
    for one in &attached {
        assert!(one.received > 150_000, "{} bytes", one.received);
    }
}

#[test]
fn a_thousand_movements_of_the_mouse_in_a_second_arrive_in_order_in_few_frames() {
    let (mut viewer, mut holder) = two_computers().open(0);
    let mut pace = Pace::of_a_new_connection();
    let mut read = Vec::new();
    let mut frames = 0;
    for now in 0..2_000 {
        if let Ok(movement) = u16::try_from(now)
            && movement < 1_000
        {
            viewer.write(&movement.to_be_bytes());
        }
        let on_the_way = FramesOnTheWay {
            of_the_channel: viewer.frames_on_the_way(),
            of_every_channel: viewer.frames_on_the_way(),
            channels: 1,
        };
        if let Some(allowance) = pace.allowance(on_the_way, now)
            && let Some(frame) = viewer.next_frame(allowance, now).unwrap()
        {
            pace.sent(now);
            frames += 1;
            let bytes = data_in(&holder.receive(&content_of(&frame), now));
            holder.handled(bytes.len(), now);
            read.extend(bytes);
        }
        while let Some(frame) = holder.next_frame(Allowance::EveryFrame, now).unwrap() {
            viewer.receive(&content_of(&frame), now);
        }
    }
    let expected = (0..1_000_u16)
        .flat_map(u16::to_be_bytes)
        .collect::<Vec<_>>();
    assert_eq!(read, expected);
    assert!(frames <= 200, "{frames} frames in two seconds");
}
