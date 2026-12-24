#![cfg(test)]

use crate::world::{data_in, frames_of, handles, pass, two_computers};
use hanji_channel::Allowance;

#[test]
fn a_program_that_prints_without_a_pause_gives_at_most_twenty_frames_a_second() {
    let (mut viewer, mut holder) = two_computers().open(0);
    let mut frames_with_output = 0;
    for now in (0..10_000).step_by(5) {
        holder.write(&[b'x'; 200]);
        for frame in frames_of(&mut holder, now) {
            let bytes = data_in(&viewer.receive(&frame, now));
            viewer.handled(bytes.len(), now);
            frames_with_output += usize::from(!bytes.is_empty());
        }
        pass(&mut viewer, &mut holder, now);
    }
    assert!(frames_with_output <= 200, "{frames_with_output} frames");
    assert!(frames_with_output >= 190, "{frames_with_output} frames");
}

#[test]
fn a_program_that_fills_each_frame_gets_no_more_than_twenty_frames_a_second() {
    let (mut viewer, mut holder) = two_computers().open(0);
    for second in 0..10 {
        let mut lengths = Vec::new();
        for now in (second * 1_000..(second + 1) * 1_000).step_by(5) {
            holder.write(&vec![b'x'; 50_000]);
            for frame in frames_of(&mut holder, now) {
                let bytes = data_in(&viewer.receive(&frame, now));
                viewer.handled(bytes.len(), now);
                lengths.push(frame.len());
            }
            pass(&mut viewer, &mut holder, now);
        }
        assert_eq!(lengths.len(), 20, "{second}");
        assert!(lengths.iter().all(|length| *length <= 65_535), "{second}");
    }
}

#[test]
fn a_number_that_is_printed_every_ten_milliseconds_waits_at_most_fifty() {
    let (mut viewer, mut holder) = two_computers().open(0);
    let mut sent = 0;
    for now in (0..60_000_u64).step_by(10) {
        holder.write(&now.to_be_bytes());
        let events = pass(&mut holder, &mut viewer, now);
        for number in handles(&mut viewer, &events, now).chunks(8) {
            let written_at = u64::from_be_bytes(number.try_into().unwrap());
            assert_eq!(written_at, sent * 10);
            assert!(now - written_at <= 50, "{written_at} waited until {now}");
            sent += 1;
        }
        pass(&mut viewer, &mut holder, now);
    }
    assert!(sent >= 5_995);
}

#[test]
fn an_echo_after_a_pause_and_a_key_are_sent_at_once() {
    let (mut viewer, mut holder) = two_computers().open(0);
    holder.write(b"output");
    pass(&mut holder, &mut viewer, 0);
    holder.write(b"soon after");
    assert_eq!(pass(&mut holder, &mut viewer, 49), []);
    assert_eq!(holder.acts_next_at(Allowance::EveryFrame), Some(50));
    assert_eq!(data_in(&pass(&mut holder, &mut viewer, 50)), b"soon after");
    holder.write(b"echo");
    assert_eq!(data_in(&pass(&mut holder, &mut viewer, 1_050)), b"echo");

    for key in [b"a", b"b"] {
        viewer.write(key);
        assert_eq!(data_in(&pass(&mut viewer, &mut holder, 2_000)), key);
    }
}
